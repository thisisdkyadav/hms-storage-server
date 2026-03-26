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
    let bind_addr = format!("0.0.0.0:{}", config.port);
    let listener = TcpListener::bind(&bind_addr).await?;

    println!("hms-storage-service listening on {}", bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}

