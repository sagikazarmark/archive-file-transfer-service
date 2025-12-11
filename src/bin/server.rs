use figment::{providers::Env, Figment};
use file_transfer_service::config::Settings;
use file_transfer_service::lib2::Downloader as DownloaderWithoutStore;
use file_transfer_service::lib2::DownloaderImpl as DownloaderWithoutStoreImpl;
use file_transfer_service::lib3::Downloader as DownloaderWithStore;
use file_transfer_service::lib3::DownloaderImpl as DownloaderWithStoreImpl;
use opendal::layers::LoggingLayer;
use opendal::Operator;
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

    // Get port from environment variable or use default
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(9080);

    let bind_addr = format!("0.0.0.0:{}", port);
    tracing::info!("Starting file transfer service on {}", bind_addr);

    let client = reqwest::Client::builder()
        // .user_agent(&config.user_agent)
        // .redirect(reqwest::redirect::Policy::limited(config.max_redirects))
        // .timeout(Duration::from_secs(if timeout > 0 {
        //     timeout
        // } else {
        //     config.default_timeout_secs
        // }))
        .build()
        .unwrap();

    let mut endpoint = Endpoint::builder();

    if let Some(store_url) = settings.store.url {
        let operator = Operator::from_uri(store_url.to_string())
            .unwrap()
            .layer(LoggingLayer::default());
        let service = DownloaderWithStoreImpl::new(client, operator);

        endpoint = endpoint.bind_with_options(service.serve(), settings.restate.service.into())
    } else {
        let service = DownloaderWithoutStoreImpl::new(client);

        endpoint = endpoint.bind_with_options(service.serve(), settings.restate.service.into())
    }

    // Create and start the HTTP server
    HttpServer::new(endpoint.build())
        .listen_and_serve(bind_addr.parse().unwrap())
        .await;
}
