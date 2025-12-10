use anyhow::{Context as AnyhowContext, Result};
use futures::StreamExt;
use opendal::{services, Operator};
use restate_sdk::{
    context::Context,
    endpoint::Endpoint,
    errors::{HandlerError, TerminalError},
    http_server::HttpServer,
    prelude::*,
    serde::Json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;

/// Parsed storage destination
#[derive(Debug, Clone)]
pub struct StorageDestination {
    pub storage_type: StorageType,
    pub bucket_or_container: String,
    pub path: String,
    pub endpoint: Option<String>,
}

#[derive(Debug, Clone)]
pub enum StorageType {
    S3,
    Azure,
    Gcs,
    Memory,
}

/// Request to transfer a file from URL to storage
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct TransferRequest {
    /// URL to download from
    pub url: String,
    /// Destination storage URL (e.g., "s3://bucket/path/to/file", "azure://container/path/to/file")
    pub destination_url: String,
    /// Optional timeout in seconds for download (0 = use service default)
    #[serde(default)]
    pub timeout_secs: u64,
    /// Optional content type to set on upload
    pub content_type: Option<String>,
}

/// Response from the transfer operation
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct TransferResponse {
    pub success: bool,
    pub destination_url: String,
    pub size_bytes: u64,
}

/// Service configuration
#[derive(Debug, Clone)]
pub struct ServiceConfig {
    /// Default timeout for HTTP requests in seconds
    pub default_timeout_secs: u64,
    /// User agent string for HTTP requests
    pub user_agent: String,
    /// Maximum number of redirects to follow
    pub max_redirects: usize,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            default_timeout_secs: 300, // 5 minutes
            user_agent: "file-transfer-service/0.1.0".to_string(),
            max_redirects: 10,
        }
    }
}

impl ServiceConfig {
    /// Create a new ServiceConfig with custom timeout
    pub fn with_timeout(timeout_secs: u64) -> Self {
        Self {
            default_timeout_secs: timeout_secs,
            ..Self::default()
        }
    }

    /// Create a new ServiceConfig with custom user agent
    pub fn with_user_agent(user_agent: String) -> Self {
        Self {
            user_agent,
            ..Self::default()
        }
    }

    /// Create a ServiceConfig from environment variables
    pub fn from_env() -> Self {
        let default_timeout_secs = std::env::var("FILE_TRANSFER_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(300);

        let user_agent = std::env::var("FILE_TRANSFER_USER_AGENT")
            .unwrap_or_else(|_| "file-transfer-service/0.1.0".to_string());

        let max_redirects = std::env::var("FILE_TRANSFER_MAX_REDIRECTS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(10);

        Self {
            default_timeout_secs,
            user_agent,
            max_redirects,
        }
    }
}

/// File transfer service
#[restate_sdk::service]
trait FileTransferService {
    /// Transfer a file from URL to object storage
    async fn transfer(
        request: Json<TransferRequest>,
    ) -> Result<Json<TransferResponse>, HandlerError>;
}

struct FileTransferServiceImpl {
    client: reqwest::Client,
    config: ServiceConfig,
}

impl FileTransferServiceImpl {
    /// Create a new FileTransferService with the given configuration
    pub fn new(config: ServiceConfig) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.default_timeout_secs))
            .user_agent(&config.user_agent)
            .redirect(reqwest::redirect::Policy::limited(config.max_redirects))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client, config })
    }

    /// Create a new FileTransferService with default settings
    pub fn with_defaults() -> Result<Self> {
        Self::new(ServiceConfig::default())
    }

    /// Create a new FileTransferService using environment variable configuration
    pub fn from_env() -> Result<Self> {
        Self::new(ServiceConfig::from_env())
    }
}

impl FileTransferService for FileTransferServiceImpl {
    async fn transfer(
        &self,
        ctx: Context<'_>,
        request: Json<TransferRequest>,
    ) -> Result<Json<TransferResponse>, HandlerError> {
        let request = request.into_inner();

        // Parse the destination URL
        let destination = parse_storage_url(&request.destination_url)
            .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))?;

        // Use per-request timeout or fall back to service default
        let timeout_secs = if request.timeout_secs > 0 {
            request.timeout_secs
        } else {
            self.config.default_timeout_secs
        };

        // Stream file directly from URL to storage in a single atomic operation
        let size_bytes = ctx
            .run(|| {
                let url = request.url.clone();
                let client = if request.timeout_secs > 0 {
                    // Create a client with custom timeout for this request
                    let custom_client = reqwest::Client::builder()
                        .timeout(Duration::from_secs(timeout_secs))
                        .user_agent(&self.config.user_agent)
                        .redirect(reqwest::redirect::Policy::limited(
                            self.config.max_redirects,
                        ))
                        .build()
                        .expect("Failed to create custom HTTP client");
                    custom_client
                } else {
                    // Use the default service client
                    self.client.clone()
                };
                let dest = destination.clone();
                let content_type = request.content_type.clone();
                async move {
                    stream_file_transfer_with_client(&client, &url, &dest, content_type.as_deref())
                        .await
                        .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))
                }
            })
            .await?;

        Ok(Json(TransferResponse {
            success: true,
            destination_url: request.destination_url,
            size_bytes,
        }))
    }
}

/// Parse storage URL into components
fn parse_storage_url(url: &str) -> Result<StorageDestination> {
    let parsed_url = Url::parse(url).context("Invalid storage URL format")?;

    let storage_type = match parsed_url.scheme() {
        "s3" => StorageType::S3,
        "azure" | "azblob" => StorageType::Azure,
        "gcs" | "gs" => StorageType::Gcs,
        "memory" => StorageType::Memory,
        scheme => anyhow::bail!("Unsupported storage scheme: {}", scheme),
    };

    let bucket_or_container = parsed_url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("Missing bucket/container name in URL"))?
        .to_string();

    let path = parsed_url.path().trim_start_matches('/').to_string();

    if path.is_empty() {
        anyhow::bail!("Missing path in storage URL");
    }

    // Extract custom endpoint from query parameters or fragment
    let endpoint = parsed_url
        .query_pairs()
        .find(|(key, _)| key == "endpoint")
        .map(|(_, value)| value.to_string());

    Ok(StorageDestination {
        storage_type,
        bucket_or_container,
        path,
        endpoint,
    })
}

/// Stream file directly from URL to storage without loading into memory
async fn stream_file_transfer_with_client(
    client: &reqwest::Client,
    url: &str,
    destination: &StorageDestination,
    content_type: Option<&str>,
) -> Result<u64> {
    // Start the HTTP request
    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| "Failed to send HTTP request")?;

    if !response.status().is_success() {
        anyhow::bail!("HTTP request failed with status: {}", response.status());
    }

    // Create storage operator
    let operator = create_operator(destination).context("Failed to create storage operator")?;

    // Get the response stream
    let mut stream = response.bytes_stream();
    let mut size_bytes = 0u64;

    // Create a writer for the storage backend
    let mut writer = if let Some(ct) = content_type {
        operator
            .writer_with(&destination.path)
            .content_type(ct)
            .await
            .context("Failed to create storage writer")?
    } else {
        operator
            .writer(&destination.path)
            .await
            .context("Failed to create storage writer")?
    };

    // Stream data directly from HTTP response to storage
    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result.with_context(|| "Failed to read chunk from HTTP response")?;

        size_bytes += chunk.len() as u64;

        writer
            .write(chunk)
            .await
            .context("Failed to write chunk to storage")?;
    }

    // Close the writer to finalize the upload
    writer
        .close()
        .await
        .context("Failed to finalize storage upload")?;

    Ok(size_bytes)
}

/// Create an OpenDAL operator for the specified storage backend using default credentials
pub fn create_operator(destination: &StorageDestination) -> Result<Operator> {
    match destination.storage_type {
        StorageType::S3 => {
            let mut builder = services::S3::default().bucket(&destination.bucket_or_container);

            // Use default credential chain (environment variables, IAM roles, etc.)
            if let Ok(region) = std::env::var("AWS_REGION") {
                builder = builder.region(&region);
            }

            if let Ok(access_key) = std::env::var("AWS_ACCESS_KEY_ID") {
                builder = builder.access_key_id(&access_key);
            }

            if let Ok(secret_key) = std::env::var("AWS_SECRET_ACCESS_KEY") {
                builder = builder.secret_access_key(&secret_key);
            }

            if let Some(endpoint) = &destination.endpoint {
                builder = builder.endpoint(endpoint);
            } else if let Ok(endpoint) = std::env::var("AWS_ENDPOINT_URL") {
                builder = builder.endpoint(&endpoint);
            }

            Ok(Operator::new(builder)?.finish())
        }
        StorageType::Azure => {
            let mut builder =
                services::Azblob::default().container(&destination.bucket_or_container);

            // Use default credential chain
            if let Ok(account_name) = std::env::var("AZURE_STORAGE_ACCOUNT") {
                builder = builder.account_name(&account_name);
            }

            if let Ok(account_key) = std::env::var("AZURE_STORAGE_KEY") {
                builder = builder.account_key(&account_key);
            }

            Ok(Operator::new(builder)?.finish())
        }
        StorageType::Gcs => {
            let mut builder = services::Gcs::default().bucket(&destination.bucket_or_container);

            // Use default credential chain (service account, environment variables, etc.)
            if let Ok(credential) = std::env::var("GOOGLE_APPLICATION_CREDENTIALS") {
                builder = builder.credential(&credential);
            }

            Ok(Operator::new(builder)?.finish())
        }
        StorageType::Memory => {
            let builder = services::Memory::default();
            Ok(Operator::new(builder)?.finish())
        }
    }
}

// Entry point for the service
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let service =
        FileTransferServiceImpl::from_env().expect("Failed to create file transfer service");

    HttpServer::new(Endpoint::builder().bind(service.serve()).build())
        .listen_and_serve("0.0.0.0:9080".parse().unwrap())
        .await;
}

// Tests module
#[cfg(test)]
mod tests;
