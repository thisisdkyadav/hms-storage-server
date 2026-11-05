mod app;
mod config;
mod error;
mod models;
mod policy;
mod signing;
mod storage;

use anyhow::Context;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::from_env().context("load config")?;
    let app_state = storage::StorageState::new(config.clone()).await?;
    let app = app::build_router(app_state);
    // LISTEN_HOST=127.0.0.1 in production: only nginx (same VM) may reach storage directly.
    let host = std::env::var("LISTEN_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let bind_addr = format!("{}:{}", host, config.port);
    let listener = TcpListener::bind(&bind_addr).await?;

    println!("hms-storage-service listening on {}", bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}

