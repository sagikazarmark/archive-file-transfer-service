# Service Implementations

This document describes the two different implementations of the file transfer service:

1. **URL-Based Service** - Creates OpenDAL operators from destination URLs (current logic)
2. **Path-Only Service** - Uses pre-configured operators with path-only requests

## Overview

### URL-Based Service (`DownloadServiceImpl`)

The URL-based service is the original implementation that creates OpenDAL operators dynamically from destination URLs. This provides maximum flexibility but recreates operators for each request.

**Key characteristics:**
- Takes full destination URLs (e.g., `s3://bucket/path/file.txt`)
- Creates operators internally using URL parsing
- Supports multiple storage backends in a single service instance
- More flexible but less efficient for high-throughput scenarios

### Path-Only Service (`PathOnlyDownloadServiceImpl`)

The path-only service uses a pre-configured OpenDAL operator and only requires a path within that storage system. This is more efficient for single-backend deployments.

**Key characteristics:**
- Takes only storage paths (e.g., `uploads/file.txt`)
- Uses a pre-configured operator injected during construction
- Limited to one storage backend per service instance
- More efficient for high-performance scenarios

## Usage Examples

### URL-Based Service

```rust
use file_transfer_service::{DownloadServiceImpl, DownloadRequest};
use restate_sdk::serde::Json;
use url::Url;

// Create service with default configuration
let service = DownloadServiceImpl::with_defaults()?;

// Create request with full destination URL
let request = Json(DownloadRequest {
    url: Url::parse("https://example.com/file.pdf")?,
    path: "downloads/file.pdf".to_string(),
    destination_url: "s3://my-bucket/uploads/file.pdf".to_string(),
    timeout_secs: 30,
    content_type: Some("application/pdf".to_string()),
});

// Download file (in a Restate handler)
let response = service.download(ctx, request).await?;
println!("Downloaded {} bytes to {}", response.size_bytes, response.destination_url);
```

### Path-Only Service

```rust
use file_transfer_service::{PathOnlyDownloadServiceImpl, PathOnlyDownloadRequest};
use opendal::{services, Operator};
use restate_sdk::serde::Json;
use url::Url;

// Pre-configure an S3 operator
let s3_builder = services::S3::default()
    .bucket("my-bucket")
    .region("us-east-1")
    .access_key_id(&std::env::var("AWS_ACCESS_KEY_ID")?)
    .secret_access_key(&std::env::var("AWS_SECRET_ACCESS_KEY")?);

let operator = Operator::new(s3_builder)?.finish();

// Create service with the pre-configured operator
let service = PathOnlyDownloadServiceImpl::with_defaults(operator)?;

// Create request with only the path
let request = Json(PathOnlyDownloadRequest {
    url: Url::parse("https://example.com/file.pdf")?,
    path: "uploads/file.pdf".to_string(), // Path within the bucket
    timeout_secs: 30,
    content_type: Some("application/pdf".to_string()),
});

// Download file (in a Restate handler)
let response = service.download_to_path(ctx, request).await?;
println!("Downloaded {} bytes to {}", response.size_bytes, response.path);
```

## Configuration

### URL-Based Service Configuration

The URL-based service supports all storage backends through URL parsing:

```rust
// S3 destinations
"s3://bucket-name/path/to/file.txt"

// Azure Blob destinations  
"azure://container-name/path/to/file.txt"

// Google Cloud Storage destinations
"gcs://bucket-name/path/to/file.txt"

// Memory storage (for testing)
"memory://container/path/to/file.txt"
```

Environment variables are automatically detected:
- **AWS S3**: `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`, `AWS_ENDPOINT_URL`
- **Azure**: `AZURE_STORAGE_ACCOUNT`, `AZURE_STORAGE_KEY`
- **GCS**: `GOOGLE_APPLICATION_CREDENTIALS`

### Path-Only Service Configuration

Pre-configure operators for specific storage backends:

#### S3 Configuration
```rust
let s3_operator = {
    let builder = services::S3::default()
        .bucket("my-bucket")
        .region("us-east-1")
        .access_key_id("your-key")
        .secret_access_key("your-secret");
    
    Operator::new(builder)?.finish()
};

let service = PathOnlyDownloadServiceImpl::with_defaults(s3_operator)?;
```

#### Azure Blob Configuration
```rust
let azure_operator = {
    let builder = services::Azblob::default()
        .container("my-container")
        .account_name("storage-account")
        .account_key("account-key");
    
    Operator::new(builder)?.finish()
};

let service = PathOnlyDownloadServiceImpl::from_env(azure_operator)?;
```

#### Google Cloud Storage Configuration
```rust
let gcs_operator = {
    let builder = services::Gcs::default()
        .bucket("my-bucket")
        .credential("/path/to/service-account.json");
    
    Operator::new(builder)?.finish()
};

let service = PathOnlyDownloadServiceImpl::new(config, gcs_operator)?;
```

## Request/Response Types

### URL-Based Service

**Request (`DownloadRequest`)**:
```rust
pub struct DownloadRequest {
    pub url: Url,                    // Source URL to download from
    pub path: String,                // Local path (for reference)
    pub destination_url: String,     // Full storage destination URL
    pub timeout_secs: u64,          // Request timeout (0 = default)
    pub content_type: Option<String>, // Content type to set
}
```

**Response (`DownloadResponse`)**:
```rust
pub struct DownloadResponse {
    pub success: bool,          // Whether the download succeeded
    pub destination_url: String, // Where the file was saved
    pub size_bytes: u64,        // Size of downloaded file
}
```

### Path-Only Service

**Request (`PathOnlyDownloadRequest`)**:
```rust
pub struct PathOnlyDownloadRequest {
    pub url: Url,                    // Source URL to download from
    pub path: String,                // Path within storage system
    pub timeout_secs: u64,          // Request timeout (0 = default)
    pub content_type: Option<String>, // Content type to set
}
```

**Response (`PathOnlyDownloadResponse`)**:
```rust
pub struct PathOnlyDownloadResponse {
    pub success: bool,    // Whether the download succeeded
    pub path: String,     // Path where file was saved
    pub size_bytes: u64,  // Size of downloaded file
}
```

## Performance Comparison

### URL-Based Service
- **Operator Creation**: New operator per request
- **Memory Usage**: Higher due to operator recreation
- **CPU Usage**: Additional parsing and configuration overhead
- **Best For**: Multi-tenant systems, dynamic storage routing

### Path-Only Service
- **Operator Creation**: One-time during service initialization
- **Memory Usage**: Lower, operator reused across requests
- **CPU Usage**: Minimal overhead per request
- **Best For**: Single-tenant systems, high-throughput scenarios

## Restate Service Integration

### URL-Based Handler

```rust
use restate_sdk::prelude::*;
use file_transfer_service::{DownloadService, DownloadServiceImpl, DownloadRequest};

#[restate_sdk::service]
trait FileTransfer {
    async fn download_file(request: Json<DownloadRequest>) -> HandlerResult<Json<DownloadResponse>>;
}

struct FileTransferService {
    download_service: DownloadServiceImpl,
}

impl FileTransfer for FileTransferService {
    async fn download_file(
        &self,
        ctx: Context<'_>,
        request: Json<DownloadRequest>,
    ) -> HandlerResult<Json<DownloadResponse>> {
        self.download_service.download(ctx, request).await
    }
}
```

### Path-Only Handler

```rust
use restate_sdk::prelude::*;
use file_transfer_service::{PathOnlyDownloadService, PathOnlyDownloadServiceImpl, PathOnlyDownloadRequest};

#[restate_sdk::service]
trait S3FileTransfer {
    async fn download_to_s3(request: Json<PathOnlyDownloadRequest>) -> HandlerResult<Json<PathOnlyDownloadResponse>>;
}

struct S3FileTransferService {
    download_service: PathOnlyDownloadServiceImpl,
}

impl S3FileTransfer for S3FileTransferService {
    async fn download_to_s3(
        &self,
        ctx: Context<'_>,
        request: Json<PathOnlyDownloadRequest>,
    ) -> HandlerResult<Json<PathOnlyDownloadResponse>> {
        self.download_service.download_to_path(ctx, request).await
    }
}
```

## Error Handling

Both services use the same error handling approach:

- **HTTP Errors**: Invalid URLs, network failures, timeout
- **Storage Errors**: Authentication failures, permission issues, storage unavailable
- **Configuration Errors**: Invalid credentials, missing environment variables

Errors are wrapped in `HandlerError` for Restate compatibility:

```rust
// Example error handling
match service.download(ctx, request).await {
    Ok(response) => println!("Success: {} bytes", response.size_bytes),
    Err(e) => eprintln!("Download failed: {}", e),
}
```

## Migration Guide

To migrate from URL-based to path-only service:

1. **Choose your storage backend** and configure the operator
2. **Update request format** - remove `destination_url`, keep `path`
3. **Update service creation** - inject the pre-configured operator
4. **Update response handling** - use `path` instead of `destination_url`

Example migration:

```rust
// Before (URL-based)
let service = DownloadServiceImpl::with_defaults()?;
let request = Json(DownloadRequest {
    url: Url::parse("https://example.com/file.txt")?,
    path: "file.txt".to_string(),
    destination_url: "s3://bucket/uploads/file.txt".to_string(),
    timeout_secs: 30,
    content_type: None,
});

// After (path-only)
let operator = Operator::new(services::S3::default().bucket("bucket"))?.finish();
let service = PathOnlyDownloadServiceImpl::with_defaults(operator)?;
let request = Json(PathOnlyDownloadRequest {
    url: Url::parse("https://example.com/file.txt")?,
    path: "uploads/file.txt".to_string(), // Just the path within bucket
    timeout_secs: 30,
    content_type: None,
});
```

## Best Practices

### URL-Based Service
- Use environment variables for credentials
- Cache service instances when possible
- Consider connection pooling for high-throughput scenarios

### Path-Only Service
- Configure operators with optimal settings (timeouts, retries)
- Reuse service instances across multiple requests
- Use different service instances for different storage backends
- Consider operator-level connection pooling

### General
- Set appropriate timeouts for your use case
- Use content-type headers when known
- Handle errors gracefully with retries where appropriate
- Monitor performance metrics for both approaches