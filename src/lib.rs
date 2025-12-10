use anyhow::{Context, Result};
use bytes::Bytes;
use opendal::{Operator, services};
use restate_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Configuration for the storage backend
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum StorageConfig {
    S3 {
        bucket: String,
        region: String,
        access_key_id: String,
        secret_access_key: String,
        #[serde(default)]
        endpoint: Option<String>,
    },
    Azure {
        container: String,
        account_name: String,
        account_key: String,
    },
    Gcs {
        bucket: String,
        credential: String,
    },
    Memory {
        // For testing
    },
}

/// Request to transfer a file from URL to storage
#[derive(Debug, Deserialize, Serialize)]
pub struct TransferRequest {
    /// URL to download from
    pub url: String,
    /// Destination path in the bucket
    pub destination_path: String,
    /// Storage configuration
    pub storage: StorageConfig,
    /// Optional timeout in seconds for download
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    /// Optional content type to set on upload
    pub content_type: Option<String>,
}

fn default_timeout() -> u64 {
    300 // 5 minutes
}

/// Response from the transfer operation
#[derive(Debug, Serialize, Deserialize)]
pub struct TransferResponse {
    pub success: bool,
    pub destination_path: String,
    pub size_bytes: usize,
    pub storage_url: Option<String>,
}

/// File transfer service
#[restate_sdk::service]
#[name = "FileTransfer"]
trait FileTransferService {
    /// Transfer a file from URL to object storage
    async fn transfer(request: TransferRequest) -> Result<TransferResponse, HandlerError>;
}

struct FileTransferServiceImpl;

impl FileTransferService for FileTransferServiceImpl {
    async fn transfer(
        _ctx: Context<'_>,
        request: TransferRequest,
    ) -> Result<TransferResponse, HandlerError> {
        // Step 1: Download file from URL
        let file_data = download_file(&request.url, request.timeout_secs)
            .await
            .map_err(|e| HandlerError::new(TerminalError::INTERNAL, e.to_string()))?;

        let size_bytes = file_data.len();

        // Step 2: Create operator for the storage backend
        let operator = create_operator(&request.storage)
            .map_err(|e| HandlerError::new(TerminalError::INTERNAL, e.to_string()))?;

        // Step 3: Upload to storage
        upload_file(
            &operator,
            &request.destination_path,
            file_data,
            request.content_type.as_deref(),
        )
        .await
        .map_err(|e| HandlerError::new(TerminalError::INTERNAL, e.to_string()))?;

        // Step 4: Generate storage URL if possible
        let storage_url = generate_storage_url(&request.storage, &request.destination_path);

        Ok(TransferResponse {
            success: true,
            destination_path: request.destination_path,
            size_bytes,
            storage_url,
        })
    }
}

/// Download file from URL
async fn download_file(url: &str, timeout_secs: u64) -> Result<Bytes> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .context("Failed to create HTTP client")?;

    let response = client
        .get(url)
        .send()
        .await
        .context("Failed to send HTTP request")?;

    if !response.status().is_success() {
        anyhow::bail!("HTTP request failed with status: {}", response.status());
    }

    let bytes = response
        .bytes()
        .await
        .context("Failed to read response body")?;

    Ok(bytes)
}

/// Create an OpenDAL operator for the specified storage backend
fn create_operator(config: &StorageConfig) -> Result<Operator> {
    match config {
        StorageConfig::S3 {
            bucket,
            region,
            access_key_id,
            secret_access_key,
            endpoint,
        } => {
            let mut builder = services::S3::default()
                .bucket(bucket)
                .region(region)
                .access_key_id(access_key_id)
                .secret_access_key(secret_access_key);

            if let Some(ep) = endpoint {
                builder = builder.endpoint(ep);
            }

            Operator::new(builder)?
                .finish()
                .context("Failed to create S3 operator")
        }
        StorageConfig::Azure {
            container,
            account_name,
            account_key,
        } => {
            let builder = services::Azblob::default()
                .container(container)
                .account_name(account_name)
                .account_key(account_key);

            Operator::new(builder)?
                .finish()
                .context("Failed to create Azure Blob operator")
        }
        StorageConfig::Gcs { bucket, credential } => {
            let builder = services::Gcs::default()
                .bucket(bucket)
                .credential(credential);

            Operator::new(builder)?
                .finish()
                .context("Failed to create GCS operator")
        }
        StorageConfig::Memory {} => {
            let builder = services::Memory::default();
            Operator::new(builder)?
                .finish()
                .context("Failed to create Memory operator")
        }
    }
}

/// Upload file to storage
async fn upload_file(
    operator: &Operator,
    path: &str,
    data: Bytes,
    content_type: Option<&str>,
) -> Result<()> {
    let mut write_opts = opendal::WriteOptions::default();
    
    if let Some(ct) = content_type {
        write_opts = write_opts.with_content_type(ct);
    }

    operator
        .write_with(path, data, write_opts)
        .await
        .context("Failed to upload file to storage")?;

    Ok(())
}

/// Generate a storage URL for the uploaded file (if applicable)
fn generate_storage_url(config: &StorageConfig, path: &str) -> Option<String> {
    match config {
        StorageConfig::S3 {
            bucket,
            region,
            endpoint,
            ..
        } => {
            if let Some(ep) = endpoint {
                Some(format!("{}/{}/{}", ep, bucket, path))
            } else {
                Some(format!(
                    "https://{}.s3.{}.amazonaws.com/{}",
                    bucket, region, path
                ))
            }
        }
        StorageConfig::Azure {
            container,
            account_name,
            ..
        } => Some(format!(
            "https://{}.blob.core.windows.net/{}/{}",
            account_name, container, path
        )),
        StorageConfig::Gcs { bucket, .. } => {
            Some(format!("https://storage.googleapis.com/{}/{}", bucket, path))
        }
        StorageConfig::Memory {} => None,
    }
}

// Entry point for the service
restate_sdk::service_main!(FileTransferServiceImpl);

// Tests module
#[cfg(test)]
mod tests;
