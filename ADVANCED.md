# Advanced Configuration Guide

## Streaming Large Files

For files larger than available memory, consider implementing streaming:

### Approach 1: Chunked Download and Upload

```rust
use futures::stream::StreamExt;
use tokio::io::AsyncWriteExt;

async fn stream_transfer(url: &str, operator: &Operator, path: &str) -> Result<()> {
    let response = reqwest::get(url).await?;
    let mut stream = response.bytes_stream();
    
    let mut buffer = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        buffer.extend_from_slice(&chunk);
        
        // Upload in chunks if buffer gets large
        if buffer.len() > 10 * 1024 * 1024 { // 10MB
            operator.write(path, buffer.clone()).await?;
            buffer.clear();
        }
    }
    
    // Upload remaining data
    if !buffer.is_empty() {
        operator.write(path, buffer).await?;
    }
    
    Ok(())
}
```

### Approach 2: Temporary File Storage

```rust
use tokio::fs::File;
use tokio::io::AsyncReadExt;

async fn transfer_via_temp_file(url: &str, operator: &Operator, path: &str) -> Result<()> {
    // Download to temp file
    let temp_path = format!("/tmp/{}", uuid::Uuid::new_v4());
    let mut file = File::create(&temp_path).await?;
    
    let response = reqwest::get(url).await?;
    let bytes = response.bytes().await?;
    file.write_all(&bytes).await?;
    
    // Upload from temp file
    let mut file = File::open(&temp_path).await?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).await?;
    
    operator.write(path, buffer).await?;
    
    // Clean up
    tokio::fs::remove_file(&temp_path).await?;
    
    Ok(())
}
```

## Custom Error Handling

Implement custom error types for better error handling:

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TransferError {
    #[error("Download failed: {0}")]
    DownloadError(#[from] reqwest::Error),
    
    #[error("Upload failed: {0}")]
    UploadError(String),
    
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),
    
    #[error("Timeout after {0} seconds")]
    Timeout(u64),
    
    #[error("File too large: {size} bytes (max: {max} bytes)")]
    FileTooLarge { size: usize, max: usize },
}
```

## Rate Limiting

Implement rate limiting for download requests:

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct RateLimitedDownloader {
    semaphore: Arc<Semaphore>,
    client: reqwest::Client,
}

impl RateLimitedDownloader {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
            client: reqwest::Client::new(),
        }
    }
    
    pub async fn download(&self, url: &str) -> Result<Bytes> {
        let _permit = self.semaphore.acquire().await?;
        let response = self.client.get(url).send().await?;
        Ok(response.bytes().await?)
    }
}
```

## URL Validation

Implement URL validation and allow-listing:

```rust
use url::Url;

pub fn validate_url(url_str: &str, allowed_domains: &[&str]) -> Result<Url> {
    let url = Url::parse(url_str)
        .map_err(|_| anyhow::anyhow!("Invalid URL"))?;
    
    // Check scheme
    if url.scheme() != "https" && url.scheme() != "http" {
        anyhow::bail!("Only HTTP(S) URLs are allowed");
    }
    
    // Check domain allowlist
    if !allowed_domains.is_empty() {
        let domain = url.host_str()
            .ok_or_else(|| anyhow::anyhow!("URL has no host"))?;
        
        if !allowed_domains.iter().any(|d| domain.ends_with(d)) {
            anyhow::bail!("Domain not in allowlist: {}", domain);
        }
    }
    
    Ok(url)
}
```

## Retry Logic

Add exponential backoff for failed operations:

```rust
use tokio::time::{sleep, Duration};

pub async fn download_with_retry(
    url: &str,
    max_retries: u32,
    base_delay: Duration,
) -> Result<Bytes> {
    let mut retries = 0;
    
    loop {
        match reqwest::get(url).await?.bytes().await {
            Ok(bytes) => return Ok(bytes),
            Err(e) if retries < max_retries => {
                retries += 1;
                let delay = base_delay * 2_u32.pow(retries - 1);
                eprintln!("Retry {} after {:?}: {}", retries, delay, e);
                sleep(delay).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
}
```

## Progress Tracking

Track transfer progress for large files:

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub struct ProgressTracker {
    total_bytes: Arc<AtomicU64>,
    transferred_bytes: Arc<AtomicU64>,
}

impl ProgressTracker {
    pub fn new(total: u64) -> Self {
        Self {
            total_bytes: Arc::new(AtomicU64::new(total)),
            transferred_bytes: Arc::new(AtomicU64::new(0)),
        }
    }
    
    pub fn update(&self, bytes: u64) {
        self.transferred_bytes.fetch_add(bytes, Ordering::Relaxed);
    }
    
    pub fn progress(&self) -> f64 {
        let total = self.total_bytes.load(Ordering::Relaxed);
        let transferred = self.transferred_bytes.load(Ordering::Relaxed);
        
        if total == 0 {
            0.0
        } else {
            (transferred as f64 / total as f64) * 100.0
        }
    }
}
```

## Multipart Upload for Large Files

For very large files, use multipart upload:

```rust
use opendal::Writer;

pub async fn multipart_upload(
    operator: &Operator,
    path: &str,
    data: Bytes,
    chunk_size: usize,
) -> Result<()> {
    let mut writer = operator.writer(path).await?;
    
    for chunk in data.chunks(chunk_size) {
        writer.write(chunk).await?;
    }
    
    writer.close().await?;
    Ok(())
}
```

## Custom Storage Backend

Implement a custom storage backend:

```rust
pub trait StorageBackend: Send + Sync {
    async fn upload(&self, path: &str, data: Bytes) -> Result<String>;
    async fn download(&self, path: &str) -> Result<Bytes>;
    async fn delete(&self, path: &str) -> Result<()>;
    async fn exists(&self, path: &str) -> Result<bool>;
}

pub struct CustomStorage {
    // Your custom implementation
}

impl StorageBackend for CustomStorage {
    async fn upload(&self, path: &str, data: Bytes) -> Result<String> {
        // Custom upload logic
        Ok(format!("https://custom.storage/{}", path))
    }
    
    // ... implement other methods
}
```

## Monitoring and Metrics

Add Prometheus metrics:

```rust
use prometheus::{Counter, Histogram, Registry};

pub struct Metrics {
    pub transfers_total: Counter,
    pub transfer_duration: Histogram,
    pub transfer_bytes: Counter,
    pub errors_total: Counter,
}

impl Metrics {
    pub fn new(registry: &Registry) -> Self {
        let transfers_total = Counter::new(
            "file_transfers_total",
            "Total number of file transfers"
        ).unwrap();
        
        let transfer_duration = Histogram::new(
            "file_transfer_duration_seconds",
            "Transfer duration in seconds"
        ).unwrap();
        
        registry.register(Box::new(transfers_total.clone())).unwrap();
        registry.register(Box::new(transfer_duration.clone())).unwrap();
        
        Self {
            transfers_total,
            transfer_duration,
            transfer_bytes: Counter::new("bytes", "bytes").unwrap(),
            errors_total: Counter::new("errors", "errors").unwrap(),
        }
    }
}
```

## Security Considerations

### Credentials Management

Use AWS Secrets Manager or similar:

```rust
use aws_sdk_secretsmanager::Client;

pub async fn get_storage_credentials(secret_name: &str) -> Result<StorageConfig> {
    let config = aws_config::load_from_env().await;
    let client = Client::new(&config);
    
    let secret = client
        .get_secret_value()
        .secret_id(secret_name)
        .send()
        .await?;
    
    let secret_string = secret.secret_string()
        .ok_or_else(|| anyhow::anyhow!("No secret string"))?;
    
    let config: StorageConfig = serde_json::from_str(secret_string)?;
    Ok(config)
}
```

### Request Signing

For secure API access:

```rust
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub fn verify_request_signature(
    payload: &[u8],
    signature: &str,
    secret: &str,
) -> Result<bool> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())?;
    mac.update(payload);
    
    let expected = hex::encode(mac.finalize().into_bytes());
    Ok(signature == expected)
}
```

## Performance Optimization

### Connection Pooling

```rust
use reqwest::Client;

pub fn create_optimized_client() -> Client {
    Client::builder()
        .pool_max_idle_per_host(10)
        .pool_idle_timeout(Some(Duration::from_secs(90)))
        .timeout(Duration::from_secs(300))
        .tcp_keepalive(Some(Duration::from_secs(60)))
        .build()
        .expect("Failed to create HTTP client")
}
```

### Concurrent Transfers

```rust
use futures::stream::{self, StreamExt};

pub async fn transfer_multiple(
    requests: Vec<TransferRequest>,
    max_concurrent: usize,
) -> Vec<Result<TransferResponse>> {
    stream::iter(requests)
        .map(|req| async move {
            // Perform transfer
            transfer_file(req).await
        })
        .buffer_unordered(max_concurrent)
        .collect()
        .await
}
```

## Testing

### Mock Storage for Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    pub struct MockStorage {
        files: Arc<Mutex<HashMap<String, Bytes>>>,
    }
    
    impl MockStorage {
        pub fn new() -> Self {
            Self {
                files: Arc::new(Mutex::new(HashMap::new())),
            }
        }
    }
    
    #[tokio::test]
    async fn test_transfer_with_mock() {
        let storage = MockStorage::new();
        // Test implementation
    }
}
```
