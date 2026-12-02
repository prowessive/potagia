use std::{
    env,
    error::Error,
    fs,
    net::SocketAddr,
    path::{Path, PathBuf},
};

use potagia::{app, storage::AssetStore};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    initialize_logging()?;

    let database_url = env::var("DATABASE_URL")?;
    let store = AssetStore::initialize(&database_url, Path::new("magia")).await?;
    let bind_address = env::var("BIND_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse::<SocketAddr>()?;
    let listener = TcpListener::bind(bind_address).await?;

    tracing::info!(address = %bind_address, "Starting Potagia web server");
    axum::serve(listener, app(store)).await?;

    Ok(())
}

fn initialize_logging() -> Result<(), Box<dyn Error + Send + Sync>> {
    let log_directory = env::var_os("LOG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("logs"));
    fs::create_dir_all(&log_directory)?;

    let file_appender = tracing_appender::rolling::daily(log_directory, "potagia.log");
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_timer(fmt::time::UtcTime::rfc_3339())
                .with_writer(std::io::stdout),
        )
        .with(
            fmt::layer()
                .with_timer(fmt::time::UtcTime::rfc_3339())
                .with_ansi(false)
                .with_writer(file_appender),
        )
        .try_init()?;

    Ok(())
}
