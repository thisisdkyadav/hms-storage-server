use chrono::{DateTime, Utc};
use mongodb::bson::{doc, oid::ObjectId, Document};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredFile {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub file_id: String,
    pub file_ref: String,
    pub policy: String,
    pub original_name: String,
    pub stored_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub checksum_sha256: String,
    pub disk_path: String,
    pub actor_id: String,
    pub actor_role: String,
    pub source_service: String,
    pub entity_hint: Option<String>,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl StoredFile {
    pub fn to_document(&self) -> Document {
        doc! {
            "file_id": &self.file_id,
            "file_ref": &self.file_ref,
            "policy": &self.policy,
            "original_name": &self.original_name,
            "stored_name": &self.stored_name,
            "content_type": &self.content_type,
            "size_bytes": self.size_bytes,
            "checksum_sha256": &self.checksum_sha256,
            "disk_path": &self.disk_path,
            "actor_id": &self.actor_id,
            "actor_role": &self.actor_role,
            "source_service": &self.source_service,
            "entity_hint": &self.entity_hint,
            "created_at": self.created_at.to_rfc3339(),
            "deleted_at": self.deleted_at.map(|value| value.to_rfc3339()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub file_id: String,
    pub file_ref: String,
    pub url: String,
    pub content_type: String,
    pub size: i64,
    pub original_name: String,
}

#[derive(Debug, Deserialize)]
pub struct SignRequest {
    pub file_ref: String,
    pub expires_in_seconds: Option<i64>,
    pub disposition: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SignResponse {
    pub url: String,
    pub expires_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_ref: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_hint: Option<String>,
}

