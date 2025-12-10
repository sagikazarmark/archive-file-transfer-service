use figment::{providers::Env, Figment};
use file_transfer_service::config::Settings;
use file_transfer_service::{DownloadService, DownloadServiceImpl};
use restate_sdk::{endpoint::Endpoint, http_server::HttpServer};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    let settings: Settings = Figment::new()
        .merge(Env::raw().split("__"))
        .extract()
        .unwrap();

    print!("Settings: {:?}", settings);

    // Create the file transfer service using environment configuration
    let service = DownloadServiceImpl::from_env().expect("Failed to create file transfer service");

    // Get port from environment variable or use default
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(9080);

    let bind_addr = format!("0.0.0.0:{}", port);
    tracing::info!("Starting file transfer service on {}", bind_addr);

    let endpoint = Endpoint::builder()
        .bind_with_options(service.serve(), settings.restate.service.into())
        .build();

    // Create and start the HTTP server
    HttpServer::new(endpoint)
        .listen_and_serve(bind_addr.parse().unwrap())
        .await;
}
