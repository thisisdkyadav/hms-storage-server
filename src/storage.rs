use std::path::{Path, PathBuf};

use axum::{extract::Multipart, http::StatusCode};
use chrono::{Datelike, Utc};
use mongodb::{
    bson::{doc, Document},
    Client, Collection,
};
use sha2::{Digest, Sha256};
use tokio::{
    fs,
    io::AsyncWriteExt,
};
use uuid::Uuid;

use crate::{
    config::Config,
    error::AppError,
    models::{SignRequest, SignResponse, StoredFile, UploadResponse},
    policy::{extension_for, FilePolicy},
    signing,
};

#[derive(Clone)]
pub struct StorageState {
    pub config: Config,
    pub files: Collection<Document>,
}

impl StorageState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let client = Client::with_uri_str(&config.mongo_uri).await?;
        let db = client.database(&config.mongo_db_name);
        let files = db.collection::<Document>("files");
        fs::create_dir_all(config.data_root.join("tmp")).await?;
        Ok(Self { config, files })
    }

    pub async fn upload_from_multipart(&self, mut multipart: Multipart) -> Result<UploadResponse, AppError> {
        let mut policy_value = String::new();
        let mut actor_id = String::new();
        let mut actor_role = String::new();
        let mut source_service = String::new();
        let mut entity_hint: Option<String> = None;
        let mut file_field_name = String::new();
        let mut original_name = String::new();
        let mut declared_content_type = String::new();
        let mut temp_path: Option<PathBuf> = None;
        let mut total_size = 0usize;
        let mut hasher = Sha256::new();

        while let Some(field) = multipart.next_field().await.map_err(|error| AppError::bad_request(error.to_string()))? {
            let name = field.name().unwrap_or_default().to_string();
            if name != "file" {
                let value = field.text().await.unwrap_or_default();
                match name.as_str() {
                    "policy" => policy_value = value,
                    "actorId" => actor_id = value,
                    "actorRole" => actor_role = value,
                    "sourceService" => source_service = value,
                    "entityHint" => entity_hint = if value.trim().is_empty() { None } else { Some(value) },
                    _ => {}
                }
                continue;
            }

            file_field_name = name;
            original_name = field.file_name().unwrap_or("upload.bin").to_string();
            declared_content_type = field.content_type().unwrap_or("application/octet-stream").to_string();

            let temp_file_path = self.config.data_root.join("tmp").join(format!("{}.upload", Uuid::new_v4()));
            let mut temp_file = fs::File::create(&temp_file_path).await?;

            let policy = FilePolicy::parse(&policy_value)?;
            let max_size = policy.spec().max_size_bytes;
            let mut field = field;

            while let Some(chunk) = field.chunk().await.map_err(|error| AppError::bad_request(error.to_string()))? {
                total_size += chunk.len();
                if total_size > max_size {
                    return Err(AppError::new(StatusCode::PAYLOAD_TOO_LARGE, "Uploaded file exceeds allowed size"));
                }
                hasher.update(&chunk);
                temp_file.write_all(&chunk).await?;
            }

            temp_file.flush().await?;
            temp_path = Some(temp_file_path);
        }

        if file_field_name.is_empty() {
            return Err(AppError::bad_request("File field is required"));
        }
        if policy_value.trim().is_empty() {
            return Err(AppError::bad_request("Policy is required"));
        }

        let policy = FilePolicy::parse(&policy_value)?;
        let detected_content_type = detect_content_type(temp_path.as_ref().ok_or_else(|| AppError::bad_request("File is required"))?, &declared_content_type).await?;
        validate_content_type(policy, &detected_content_type)?;

        let file_id = Uuid::new_v4().to_string();
        let file_ref = format!("media://{}", file_id);
        let now = Utc::now();
        let year = now.year();
        let month = now.month();
        let shard = &file_id[..2];
        let extension = extension_for(&detected_content_type, &original_name);
        let spec = policy.spec();
        let stored_name = format!("{}.{}", file_id, extension);
        let relative_path = Path::new(spec.key)
            .join(year.to_string())
            .join(format!("{:02}", month))
            .join(shard)
            .join(&stored_name);
        let final_path = self.config.data_root.join(&relative_path);

        if let Some(parent) = final_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        let temp_path = temp_path.expect("checked above");
        fs::rename(&temp_path, &final_path).await?;

        let checksum_sha256 = hex::encode(hasher.finalize());
        let record = StoredFile {
            id: mongodb::bson::oid::ObjectId::new(),
            file_id: file_id.clone(),
            file_ref: file_ref.clone(),
            policy: spec.key.to_string(),
            original_name: original_name.clone(),
            stored_name: stored_name.clone(),
            content_type: detected_content_type.clone(),
            size_bytes: total_size as i64,
            checksum_sha256,
            disk_path: final_path.to_string_lossy().to_string(),
            actor_id,
            actor_role,
            source_service,
            entity_hint,
            created_at: now,
            deleted_at: None,
        };

        self.files.insert_one(record.to_document()).await?;

        let sign = self.sign_file(SignRequest {
            file_ref: file_ref.clone(),
            expires_in_seconds: Some(self.config.signed_url_ttl_seconds),
            disposition: Some("inline".to_string()),
        }).await?;

        Ok(UploadResponse {
            file_id,
            file_ref,
            url: sign.url,
            content_type: detected_content_type,
            size: total_size as i64,
            original_name,
        })
    }

    pub async fn sign_file(&self, request: SignRequest) -> Result<SignResponse, AppError> {
        let file_id = parse_file_ref(&request.file_ref)?;
        let record = self.find_file(&file_id).await?;
        let ttl = request
            .expires_in_seconds
            .unwrap_or(self.config.signed_url_ttl_seconds)
            .clamp(1, 3600);
        let disposition = request.disposition.unwrap_or_else(|| "inline".to_string());
        let expires_at = signing::compute_expiry(ttl);
        let signature = signing::build_signature(
            &self.config.signing_secret,
            &file_id,
            expires_at.timestamp(),
            &disposition,
        )?;

        Ok(SignResponse {
            url: format!(
                "/v1/files/{}?expires={}&disposition={}&signature={}",
                record.get_str("file_id").unwrap_or(&file_id),
                expires_at.timestamp(),
                disposition,
                signature
            ),
            expires_at: expires_at.to_rfc3339(),
            file_id: record.get_str("file_id").ok().map(str::to_string),
            file_ref: record.get_str("file_ref").ok().map(str::to_string),
            policy: record.get_str("policy").ok().map(str::to_string),
            actor_id: record.get_str("actor_id").ok().map(str::to_string),
            actor_role: record.get_str("actor_role").ok().map(str::to_string),
            entity_hint: record.get_str("entity_hint").ok().map(str::to_string),
        })
    }

    pub async fn find_file(&self, file_id: &str) -> Result<Document, AppError> {
        self.files
            .find_one(doc! { "file_id": file_id, "deleted_at": { "$eq": bson_null() } })
            .await?
            .ok_or_else(|| AppError::not_found("File not found"))
    }
}

pub fn parse_file_ref(file_ref: &str) -> Result<String, AppError> {
    let trimmed = file_ref.trim();
    if let Some(rest) = trimmed.strip_prefix("media://") {
        if rest.is_empty() {
            return Err(AppError::bad_request("Invalid file ref"));
        }
        return Ok(rest.to_string());
    }
    Err(AppError::bad_request("Invalid file ref"))
}

pub fn bson_null() -> mongodb::bson::Bson {
    mongodb::bson::Bson::Null
}

pub async fn read_file_bytes(document: &Document) -> Result<Vec<u8>, AppError> {
    let path = document
        .get_str("disk_path")
        .map_err(|_| AppError::internal("Stored file path missing"))?;
    Ok(fs::read(path).await?)
}

pub async fn detect_content_type(path: &Path, declared_content_type: &str) -> Result<String, AppError> {
    let file_bytes = fs::read(path).await?;
    if let Some(kind) = infer::get(&file_bytes) {
        return Ok(kind.mime_type().to_string());
    }

    Ok(declared_content_type.to_string())
}

/// Word, Excel and PowerPoint files, old (OLE) and new (OOXML) formats.
pub fn is_office_document(content_type: &str) -> bool {
    matches!(
        content_type,
        "application/msword"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "application/vnd.ms-excel"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            | "application/vnd.ms-powerpoint"
            | "application/vnd.openxmlformats-officedocument.presentationml.presentation"
    )
}

pub fn validate_content_type(policy: FilePolicy, content_type: &str) -> Result<(), AppError> {
    let spec = policy.spec();
    let is_pdf = content_type == "application/pdf";
    let is_image = matches!(
        content_type,
        "image/png" | "image/jpeg" | "image/webp" | "image/gif"
    );

    // The face scanner software only takes JPEG or PNG.
    let is_image = if matches!(policy, FilePolicy::DiningBioPhoto) {
        matches!(content_type, "image/png" | "image/jpeg")
    } else {
        is_image
    };
    let is_document = is_office_document(content_type);
    let allowed = (spec.allow_pdf && is_pdf) || (spec.allow_images && is_image) || (spec.allow_documents && is_document);
    if !allowed {
        return Err(AppError::bad_request("Uploaded file type is not allowed for this policy"));
    }

    Ok(())
}
