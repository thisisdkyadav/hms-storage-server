use axum::{
    extract::DefaultBodyLimit,
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::Deserialize;

use crate::{
    error::AppError,
    models::SignRequest,
    signing,
    storage::{read_file_bytes, StorageState},
};

#[derive(Deserialize)]
struct DownloadQuery {
    expires: i64,
    disposition: Option<String>,
    signature: String,
}

pub fn build_router(state: StorageState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/internal/v1/files", post(upload_file))
        .route("/internal/v1/files/sign", post(sign_file))
        .route("/internal/v1/files/:file_id/meta", get(file_metadata))
        .route("/internal/v1/files/:file_id/content", get(fetch_internal_file))
        .route("/internal/v1/files/:file_id", delete(delete_file))
        .route("/v1/files/:file_id", get(download_file))
        .layer(DefaultBodyLimit::max(20 * 1024 * 1024))
        .with_state(state)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

fn require_internal_key(headers: &HeaderMap, state: &StorageState) -> Result<(), AppError> {
    let received = headers
        .get("x-storage-internal-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    if received != state.config.internal_api_key {
        return Err(AppError::unauthorized("Invalid internal API key"));
    }

    Ok(())
}

async fn upload_file(
    State(state): State<StorageState>,
    headers: HeaderMap,
    multipart: Multipart,
) -> Result<Json<crate::models::UploadResponse>, AppError> {
    require_internal_key(&headers, &state)?;
    let response = state.upload_from_multipart(multipart).await?;
    Ok(Json(response))
}

async fn sign_file(
    State(state): State<StorageState>,
    headers: HeaderMap,
    Json(request): Json<SignRequest>,
) -> Result<Json<crate::models::SignResponse>, AppError> {
    require_internal_key(&headers, &state)?;
    Ok(Json(state.sign_file(request).await?))
}

async fn file_metadata(
    State(state): State<StorageState>,
    headers: HeaderMap,
    Path(file_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_internal_key(&headers, &state)?;
    let document = state.find_file(&file_id).await?;

    Ok(Json(serde_json::json!({
        "file_id": document.get_str("file_id").unwrap_or(&file_id),
        "file_ref": document.get_str("file_ref").unwrap_or(""),
        "policy": document.get_str("policy").unwrap_or(""),
        "actor_id": document.get_str("actor_id").unwrap_or(""),
        "actor_role": document.get_str("actor_role").unwrap_or(""),
        "entity_hint": document.get_str("entity_hint").ok(),
        "content_type": document.get_str("content_type").unwrap_or(""),
    })))
}

async fn fetch_internal_file(
    State(state): State<StorageState>,
    headers: HeaderMap,
    Path(file_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    require_internal_key(&headers, &state)?;
    let document = state.find_file(&file_id).await?;
    let bytes = read_file_bytes(&document).await?;
    let content_type = document
        .get_str("content_type")
        .unwrap_or("application/octet-stream")
        .to_string();

    Ok((
        [(header::CONTENT_TYPE, content_type)],
        bytes,
    ))
}

async fn download_file(
    State(state): State<StorageState>,
    Path(file_id): Path<String>,
    Query(query): Query<DownloadQuery>,
) -> Result<impl IntoResponse, AppError> {
    let disposition = query.disposition.unwrap_or_else(|| "inline".to_string());
    signing::verify_signature(
        &state.config.signing_secret,
        &file_id,
        query.expires,
        &disposition,
        &query.signature,
    )?;

    let document = state.find_file(&file_id).await?;
    let bytes = read_file_bytes(&document).await?;
    let content_type = document
        .get_str("content_type")
        .unwrap_or("application/octet-stream")
        .to_string();
    let original_name = document
        .get_str("original_name")
        .unwrap_or("file")
        .to_string();

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CONTENT_DISPOSITION,
                format!("{}; filename=\"{}\"", disposition, original_name),
            ),
        ],
        bytes,
    ))
}

async fn delete_file(
    State(state): State<StorageState>,
    headers: HeaderMap,
    Path(file_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_internal_key(&headers, &state)?;
    let document = state.find_file(&file_id).await?;
    let path = document
        .get_str("disk_path")
        .map_err(|_| AppError::internal("Stored file path missing"))?
        .to_string();

    let _ = tokio::fs::remove_file(path).await;
    state
        .files
        .update_one(
            mongodb::bson::doc! { "file_id": &file_id },
            mongodb::bson::doc! { "$set": { "deleted_at": chrono::Utc::now().to_rfc3339() } },
        )
        .await?;

    Ok(Json(serde_json::json!({ "success": true, "fileId": file_id })))
}
