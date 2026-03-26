use std::{env, path::PathBuf};

use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub mongo_uri: String,
    pub mongo_db_name: String,
    pub data_root: PathBuf,
    pub internal_api_key: String,
    pub signing_secret: String,
    pub signed_url_ttl_seconds: i64,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let port = env::var("PORT")
            .unwrap_or_else(|_| "5100".to_string())
            .parse::<u16>()
            .context("invalid PORT")?;

        let mongo_uri = env::var("MONGO_URI").context("MONGO_URI is required")?;
        let mongo_db_name = env::var("MONGO_DB_NAME").unwrap_or_else(|_| "hms_storage".to_string());
        let data_root = PathBuf::from(env::var("DATA_ROOT").unwrap_or_else(|_| "./data".to_string()));
        let internal_api_key = env::var("INTERNAL_API_KEY").context("INTERNAL_API_KEY is required")?;
        let signing_secret = env::var("SIGNING_SECRET").context("SIGNING_SECRET is required")?;
        let signed_url_ttl_seconds = env::var("SIGNED_URL_TTL_SECONDS")
            .unwrap_or_else(|_| "300".to_string())
            .parse::<i64>()
            .context("invalid SIGNED_URL_TTL_SECONDS")?;

        Ok(Self {
            port,
            mongo_uri,
            mongo_db_name,
            data_root,
            internal_api_key,
            signing_secret,
            signed_url_ttl_seconds,
        })
    }
}

