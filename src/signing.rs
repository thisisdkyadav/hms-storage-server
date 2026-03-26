use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::error::AppError;

type HmacSha256 = Hmac<Sha256>;

pub fn build_signature(secret: &str, file_id: &str, expires_at: i64, disposition: &str) -> Result<String, AppError> {
    let payload = format!("{file_id}:{expires_at}:{disposition}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| AppError::internal("Invalid signing secret"))?;
    mac.update(payload.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub fn verify_signature(secret: &str, file_id: &str, expires_at: i64, disposition: &str, signature: &str) -> Result<(), AppError> {
    if Utc::now().timestamp() > expires_at {
        return Err(AppError::unauthorized("Signed URL expired"));
    }

    let expected = build_signature(secret, file_id, expires_at, disposition)?;
    if expected != signature {
        return Err(AppError::unauthorized("Invalid signed URL"));
    }

    Ok(())
}

pub fn compute_expiry(ttl_seconds: i64) -> chrono::DateTime<Utc> {
    Utc::now() + Duration::seconds(ttl_seconds.max(30))
}

