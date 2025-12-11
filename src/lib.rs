use anyhow::{Context as AnyhowContext, Result};
use futures::StreamExt;
use opendal::{services, Operator, Scheme};
use restate_sdk::{
    context::Context,
    errors::{HandlerError, TerminalError},
    prelude::*,
    serde::Json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, time::Duration};
use url::Url;

/// # Environment Variable Support
///
/// This service now supports automatic credential detection using environment variables.
/// The new `create_operator` function will automatically pick up standard environment
/// variables for each storage provider:
///
/// ## AWS S3
/// - `AWS_ACCESS_KEY_ID` - AWS access key ID
/// - `AWS_SECRET_ACCESS_KEY` - AWS secret access key
/// - `AWS_SESSION_TOKEN` - AWS session token (for temporary credentials)
/// - `AWS_REGION` - AWS region (e.g., "us-east-1")
/// - `AWS_ENDPOINT_URL` - Custom S3-compatible endpoint
///
/// ## Azure Blob Storage
/// - `AZURE_STORAGE_ACCOUNT` - Storage account name
/// - `AZURE_STORAGE_KEY` - Storage account key
///
/// ## Google Cloud Storage
/// - `GOOGLE_APPLICATION_CREDENTIALS` - Path to service account JSON file
///
/// ## Example Usage with Environment Variables
/// ```bash
/// # Set AWS credentials
/// export AWS_ACCESS_KEY_ID="your-access-key"
/// export AWS_SECRET_ACCESS_KEY="your-secret-key"
/// export AWS_REGION="us-east-1"
///
/// # Or for Azure
/// export AZURE_STORAGE_ACCOUNT="youraccount"
/// export AZURE_STORAGE_KEY="your-key"
///
/// # Or for GCS
/// export GOOGLE_APPLICATION_CREDENTIALS="/path/to/service-account.json"
/// ```
///
/// The service will automatically detect and use these credentials without
/// requiring them to be specified in the destination URL.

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
pub struct DownloadRequest {
    /// URL to download from
    pub url: Url,
    // Some path
    pub path: PathBuf,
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
pub struct DownloadResponse {
    pub success: bool,
    pub destination_url: String,
    pub size_bytes: u64,
}

/// Request for path-only download service (operator is pre-configured)
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PathOnlyDownloadRequest {
    /// URL to download from
    pub url: Url,
    /// Path within the storage system (relative to operator's root)
    pub path: String,
    /// Timeout in seconds (0 = use service default)
    #[serde(default)]
    pub timeout_secs: u64,
    /// Optional content type to set on the uploaded file
    #[serde(default)]
    pub content_type: Option<String>,
}

/// Response for path-only download service
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct PathOnlyDownloadResponse {
    pub success: bool,
    pub path: String,
    pub size_bytes: u64,
}

/// Enhanced request that supports both URL-based and path-only downloads
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct EnhancedDownloadRequest {
    /// URL to download from
    pub url: Url,
    /// Path for the file
    pub path: String,
    /// Optional destination URL (if not provided, uses injected operator)
    pub destination_url: Option<String>,
    /// Timeout in seconds (0 = use service default)
    #[serde(default)]
    pub timeout_secs: u64,
    /// Optional content type to set on the uploaded file
    #[serde(default)]
    pub content_type: Option<String>,
}

/// Enhanced response that works for both patterns
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct EnhancedDownloadResponse {
    pub success: bool,
    pub path: String,
    pub destination_url: Option<String>,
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

fn default_timeout() -> u64 {
    300 // 5 minutes
}

fn default_user_agent() -> String {
    "file-transfer-service/1.0".to_string()
}

fn default_max_redirects() -> usize {
    3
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
/// Download service trait for URL-based downloads
pub trait DownloadService {
    /// Download a file from URL and save it to object storage
    async fn download(
        &self,
        ctx: Context<'_>,
        request: Json<DownloadRequest>,
    ) -> Result<Json<DownloadResponse>, HandlerError>;
}

/// Path-only download service that works with a pre-configured operator
pub trait PathOnlyDownloadService {
    /// Download a file from URL and save it to the pre-configured storage using only a path
    async fn download_to_path(
        &self,
        ctx: Context<'_>,
        request: Json<PathOnlyDownloadRequest>,
    ) -> Result<Json<PathOnlyDownloadResponse>, HandlerError>;
}

/// Enhanced file transfer service that supports both URL-based and path-only downloads
#[restate_sdk::service]
pub trait EnhancedFileTransfer {
    /// Download using URL-based approach (creates operator from destination URL)
    async fn download_with_url(
        request: Json<DownloadRequest>,
    ) -> HandlerResult<Json<DownloadResponse>>;

    /// Download using path-only approach (uses pre-configured operator)
    async fn download_with_path(
        request: Json<PathOnlyDownloadRequest>,
    ) -> HandlerResult<Json<PathOnlyDownloadResponse>>;

    /// Enhanced download that supports both patterns in one method
    async fn download_enhanced(
        request: Json<EnhancedDownloadRequest>,
    ) -> HandlerResult<Json<EnhancedDownloadResponse>>;
}

pub struct DownloadServiceImpl {
    config: ServiceConfig,
}

/// Path-only download service implementation with injected operator
pub struct PathOnlyDownloadServiceImpl {
    config: ServiceConfig,
    operator: Operator,
}

/// Enhanced service implementation that supports both patterns
pub struct EnhancedFileTransferService {
    config: ServiceConfig,
    operator: Option<Operator>, // None means use URL-based approach
}

impl DownloadServiceImpl {
    /// Create a new FileTransferService with the given configuration
    pub fn new(config: ServiceConfig) -> Result<Self> {
        Ok(Self { config })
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

impl EnhancedFileTransferService {
    /// Create service with URL-based approach (no pre-configured operator)
    pub fn new_url_based(config: ServiceConfig) -> Result<Self> {
        Ok(Self {
            config,
            operator: None,
        })
    }

    /// Create service with path-only approach (pre-configured operator)
    pub fn new_path_only(config: ServiceConfig, operator: Operator) -> Result<Self> {
        Ok(Self {
            config,
            operator: Some(operator),
        })
    }

    /// Create URL-based service with defaults
    pub fn url_based_with_defaults() -> Result<Self> {
        Self::new_url_based(ServiceConfig::default())
    }

    /// Create path-only service with defaults
    pub fn path_only_with_defaults(operator: Operator) -> Result<Self> {
        Self::new_path_only(ServiceConfig::default(), operator)
    }

    /// Create URL-based service from environment
    pub fn url_based_from_env() -> Result<Self> {
        Self::new_url_based(ServiceConfig::from_env())
    }

    /// Create path-only service from environment
    pub fn path_only_from_env(operator: Operator) -> Result<Self> {
        Self::new_path_only(ServiceConfig::from_env(), operator)
    }
}

impl PathOnlyDownloadServiceImpl {
    /// Create a new PathOnlyDownloadService with the given configuration and operator
    pub fn new(config: ServiceConfig, operator: Operator) -> Result<Self> {
        Ok(Self { config, operator })
    }

    /// Create a new PathOnlyDownloadService with default settings and the given operator
    pub fn with_defaults(operator: Operator) -> Result<Self> {
        Self::new(ServiceConfig::default(), operator)
    }

    /// Create a new PathOnlyDownloadService using environment variable configuration and the given operator
    pub fn from_env(operator: Operator) -> Result<Self> {
        Self::new(ServiceConfig::from_env(), operator)
    }
}

impl DownloadService for DownloadServiceImpl {
    async fn download(
        &self,
        ctx: Context<'_>,
        request: Json<DownloadRequest>,
    ) -> Result<Json<DownloadResponse>, HandlerError> {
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
                let timeout = timeout_secs;
                let dest = destination.clone();
                let content_type = request.content_type.clone();
                let config = self.config.clone();

                async move {
                    // Create client builder and apply timeout
                    let client = reqwest::Client::builder()
                        .user_agent(&config.user_agent)
                        .redirect(reqwest::redirect::Policy::limited(config.max_redirects))
                        .timeout(Duration::from_secs(if timeout > 0 {
                            timeout
                        } else {
                            config.default_timeout_secs
                        }))
                        .build()
                        .map_err(|e| {
                            HandlerError::from(TerminalError::new(format!(
                                "Failed to create HTTP client: {}",
                                e
                            )))
                        })?;

                    stream_file_transfer_with_client(&client, url, &dest, content_type.as_deref())
                        .await
                        .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))
                }
            })
            .await?;

        Ok(Json(DownloadResponse {
            success: true,
            destination_url: request.destination_url,
            size_bytes,
        }))
    }
}

impl EnhancedFileTransfer for EnhancedFileTransferService {
    async fn download_with_url(
        &self,
        ctx: Context<'_>,
        request: Json<DownloadRequest>,
    ) -> HandlerResult<Json<DownloadResponse>> {
        let url_service = DownloadServiceImpl::new(self.config.clone())?;
        url_service.download(ctx, request).await
    }

    async fn download_with_path(
        &self,
        ctx: Context<'_>,
        request: Json<PathOnlyDownloadRequest>,
    ) -> HandlerResult<Json<PathOnlyDownloadResponse>> {
        let operator = self.operator.as_ref().ok_or_else(|| {
            HandlerError::from(TerminalError::new(
                "No operator configured for path-only downloads".to_string(),
            ))
        })?;

        let path_service = PathOnlyDownloadServiceImpl::new(self.config.clone(), operator.clone())?;
        path_service.download_to_path(ctx, request).await
    }

    async fn download_enhanced(
        &self,
        ctx: Context<'_>,
        request: Json<EnhancedDownloadRequest>,
    ) -> HandlerResult<Json<EnhancedDownloadResponse>> {
        let request = request.into_inner();

        // Decide which approach to use based on request
        if let Some(destination_url) = &request.destination_url {
            // Use URL-based approach
            let url_request = Json(DownloadRequest {
                url: request.url.clone(),
                path: request.path.clone().into(),
                destination_url: destination_url.clone(),
                timeout_secs: request.timeout_secs,
                content_type: request.content_type.clone(),
            });

            let response = self.download_with_url(ctx, url_request).await?;
            Ok(Json(EnhancedDownloadResponse {
                success: response.0.success,
                path: request.path,
                destination_url: Some(response.0.destination_url),
                size_bytes: response.0.size_bytes,
            }))
        } else {
            // Use path-only approach
            let path_request = Json(PathOnlyDownloadRequest {
                url: request.url,
                path: request.path.clone(),
                timeout_secs: request.timeout_secs,
                content_type: request.content_type,
            });

            let response = self.download_with_path(ctx, path_request).await?;
            Ok(Json(EnhancedDownloadResponse {
                success: response.0.success,
                path: response.0.path,
                destination_url: None,
                size_bytes: response.0.size_bytes,
            }))
        }
    }
}

impl PathOnlyDownloadService for PathOnlyDownloadServiceImpl {
    async fn download_to_path(
        &self,
        ctx: Context<'_>,
        request: Json<PathOnlyDownloadRequest>,
    ) -> Result<Json<PathOnlyDownloadResponse>, HandlerError> {
        let request = request.into_inner();

        // Use per-request timeout or fall back to service default
        let timeout_secs = if request.timeout_secs > 0 {
            request.timeout_secs
        } else {
            self.config.default_timeout_secs
        };

        // Stream file directly from URL to storage using the injected operator
        let size_bytes = ctx
            .run(|| {
                let url = request.url.clone();
                let path = request.path.clone();
                let timeout = timeout_secs;
                let content_type = request.content_type.clone();
                let config = self.config.clone();
                let operator = self.operator.clone();

                async move {
                    // Create client builder and apply timeout
                    let client = reqwest::Client::builder()
                        .user_agent(&config.user_agent)
                        .redirect(reqwest::redirect::Policy::limited(config.max_redirects))
                        .timeout(Duration::from_secs(if timeout > 0 {
                            timeout
                        } else {
                            config.default_timeout_secs
                        }))
                        .build()
                        .map_err(|e| {
                            HandlerError::from(TerminalError::new(format!(
                                "Failed to create HTTP client: {}",
                                e
                            )))
                        })?;

                    stream_file_transfer_with_operator(
                        &client,
                        url,
                        &operator,
                        &path,
                        content_type.as_deref(),
                    )
                    .await
                    .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))
                }
            })
            .await?;

        Ok(Json(PathOnlyDownloadResponse {
            success: true,
            path: request.path,
            size_bytes,
        }))
    }
}

/// Parse storage URL into components
pub fn parse_storage_url(url: &str) -> Result<StorageDestination> {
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
    url: Url,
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

/// Stream file transfer using a pre-configured operator
async fn stream_file_transfer_with_operator(
    client: &reqwest::Client,
    url: Url,
    operator: &Operator,
    path: &str,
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

    // Get the response stream
    let mut stream = response.bytes_stream();
    let mut size_bytes = 0u64;

    // Create a writer for the storage backend using the provided operator
    let mut writer = if let Some(ct) = content_type {
        operator
            .writer_with(path)
            .content_type(ct)
            .await
            .context("Failed to create storage writer")?
    } else {
        operator
            .writer(path)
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

/// Create an OpenDAL operator using from_iter with fallback to manual creation
pub fn create_operator(destination: &StorageDestination) -> Result<Operator> {
    // Try using from_iter first for better credential chain support
    match create_operator_from_iter(destination) {
        Ok(op) => Ok(op),
        Err(_) => {
            // Fallback to the current manual approach
            create_operator_manual(destination)
        }
    }
}

/// Create an OpenDAL operator using from_iter approach (for OpenDAL 0.49)
fn create_operator_from_iter(destination: &StorageDestination) -> Result<Operator> {
    let config = build_opendal_config(destination)?;
    let scheme = get_scheme(destination);

    Operator::via_iter(scheme, config).context("Failed to create operator from config")
}

/// Build OpenDAL configuration from destination and environment variables
fn build_opendal_config(destination: &StorageDestination) -> Result<Vec<(String, String)>> {
    let mut config = Vec::new();

    match destination.storage_type {
        StorageType::S3 => {
            config.push((
                "bucket".to_string(),
                destination.bucket_or_container.clone(),
            ));

            // Add root if path is specified
            if !destination.path.is_empty() {
                config.push(("root".to_string(), format!("/{}", destination.path)));
            }

            // Automatically pick up environment variables
            if let Ok(region) = std::env::var("AWS_REGION") {
                config.push(("region".to_string(), region));
            }
            if let Ok(access_key) = std::env::var("AWS_ACCESS_KEY_ID") {
                config.push(("access_key_id".to_string(), access_key));
            }
            if let Ok(secret_key) = std::env::var("AWS_SECRET_ACCESS_KEY") {
                config.push(("secret_access_key".to_string(), secret_key));
            }
            if let Ok(session_token) = std::env::var("AWS_SESSION_TOKEN") {
                config.push(("session_token".to_string(), session_token));
            }

            // Custom endpoint support
            if let Some(endpoint) = &destination.endpoint {
                config.push(("endpoint".to_string(), endpoint.clone()));
            } else if let Ok(endpoint) = std::env::var("AWS_ENDPOINT_URL") {
                config.push(("endpoint".to_string(), endpoint));
            }
        }
        StorageType::Azure => {
            config.push((
                "container".to_string(),
                destination.bucket_or_container.clone(),
            ));

            if !destination.path.is_empty() {
                config.push(("root".to_string(), format!("/{}", destination.path)));
            }

            // Automatically pick up environment variables
            if let Ok(account_name) = std::env::var("AZURE_STORAGE_ACCOUNT") {
                config.push(("account_name".to_string(), account_name));
            }
            if let Ok(account_key) = std::env::var("AZURE_STORAGE_KEY") {
                config.push(("account_key".to_string(), account_key));
            }
        }
        StorageType::Gcs => {
            config.push((
                "bucket".to_string(),
                destination.bucket_or_container.clone(),
            ));

            if !destination.path.is_empty() {
                config.push(("root".to_string(), format!("/{}", destination.path)));
            }

            // Automatically pick up environment variables
            if let Ok(credential) = std::env::var("GOOGLE_APPLICATION_CREDENTIALS") {
                config.push(("credential".to_string(), credential));
            }
        }
        StorageType::Memory => {
            // Memory service doesn't need credentials
        }
    }

    Ok(config)
}

/// Get the scheme for the storage type
fn get_scheme(destination: &StorageDestination) -> Scheme {
    match destination.storage_type {
        StorageType::S3 => Scheme::S3,
        StorageType::Azure => Scheme::Azblob,
        StorageType::Gcs => Scheme::Gcs,
        StorageType::Memory => Scheme::Memory,
    }
}

/// Create an OpenDAL operator using the original manual approach (fallback)
fn create_operator_manual(destination: &StorageDestination) -> Result<Operator> {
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

pub mod common;
pub mod config;
pub mod lib2;
pub mod lib3;

// Tests module
#[cfg(test)]
mod tests;
