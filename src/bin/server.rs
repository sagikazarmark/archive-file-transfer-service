use file_transfer_service::{FileTransferService, FileTransferServiceImpl};
use restate_sdk::{endpoint::Endpoint, http_server::HttpServer};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    // Create the file transfer service using environment configuration
    let service =
        FileTransferServiceImpl::from_env().expect("Failed to create file transfer service");

    // Get port from environment variable or use default
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(9080);

    let bind_addr = format!("0.0.0.0:{}", port);
    tracing::info!("Starting file transfer service on {}", bind_addr);

    // Create and start the HTTP server
    HttpServer::new(Endpoint::builder().bind(service.serve()).build())
        .listen_and_serve(bind_addr.parse().unwrap())
        .await;
}
