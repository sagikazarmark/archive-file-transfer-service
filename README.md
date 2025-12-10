# File Transfer Restate Service

A Restate service written in Rust that downloads files from URLs and uploads them to object storage (S3, Azure Blob, GCS, or any S3-compatible storage like Cloudflare R2). Features memory-efficient streaming for large files and uses default credential chains for authentication.

## Features

- ✅ Download files from any HTTP/HTTPS URL
- ✅ Memory-efficient streaming (handles files from 5MB to 5GB+)
- ✅ Upload to multiple storage backends:
  - AWS S3
  - Azure Blob Storage
  - Google Cloud Storage
  - S3-compatible storage (e.g., Cloudflare R2, MinIO, DigitalOcean Spaces)
- ✅ Simple URL-based destination format
- ✅ Default credential chain support (environment variables, IAM roles, service accounts)
- ✅ Unified object storage abstraction via OpenDAL
- ✅ Compiles to WebAssembly (wasm32-unknown-unknown)
- ✅ Deployable to Cloudflare Workers
- ✅ Durable execution via Restate
- ✅ Type-safe configuration
- ✅ Configurable timeouts and content types

## Architecture

This service uses:
- **Restate SDK**: For durable, reliable service execution with fault tolerance
- **OpenDAL**: Universal object storage abstraction supporting all major providers
- **Reqwest**: HTTP client with streaming support and WASM compatibility
- **Worker**: Cloudflare Workers runtime for Rust

The service streams data directly from HTTP responses to storage without loading entire files into memory, making it suitable for large file transfers.

## Prerequisites

- Rust 1.70+ with `wasm32-unknown-unknown` target
- Restate runtime (for local development)
- Cloudflare account (for Workers deployment)
- Wrangler CLI (for deployment)

```bash
# Install Rust toolchain with WASM target
rustup target add wasm32-unknown-unknown

# Install wrangler
npm install -g wrangler

# Install worker-build for WASM compilation
cargo install worker-build
```

## Configuration

This service uses default credential chains and environment variables instead of requiring credentials in API requests. This is more secure and follows cloud best practices.

### Service Configuration

The service can be configured via environment variables:

#### Service Settings
```bash
# Default timeout for HTTP requests (default: 300 seconds)
export FILE_TRANSFER_TIMEOUT_SECS=600

# User agent for HTTP requests (default: file-transfer-service/0.1.0)
export FILE_TRANSFER_USER_AGENT="MyApp/1.0 file-transfer-service/0.1.0"

# Maximum redirects to follow (default: 10)
export FILE_TRANSFER_MAX_REDIRECTS=5
```

### Enhanced Environment Variable Support

The service now uses an improved credential detection system that automatically picks up standard environment variables for all storage providers. This provides better integration with existing tooling and cloud environments.

#### AWS S3 / S3-Compatible Storage
```bash
# Standard AWS environment variables (automatically detected)
export AWS_REGION=us-east-1
export AWS_ACCESS_KEY_ID=your-access-key
export AWS_SECRET_ACCESS_KEY=your-secret-key
export AWS_SESSION_TOKEN=your-session-token  # For temporary credentials
export AWS_ENDPOINT_URL=https://custom-endpoint.com  # For S3-compatible storage

# Examples for different providers:
# Cloudflare R2
export AWS_ACCESS_KEY_ID=your-r2-token
export AWS_SECRET_ACCESS_KEY=your-r2-secret
export AWS_ENDPOINT_URL=https://account.r2.cloudflarestorage.com
export AWS_REGION=auto

# MinIO
export AWS_ACCESS_KEY_ID=minioadmin
export AWS_SECRET_ACCESS_KEY=minioadmin
export AWS_ENDPOINT_URL=https://minio.yourdomain.com
export AWS_REGION=us-east-1
```

#### Azure Blob Storage
```bash
# Standard Azure environment variables (automatically detected)
export AZURE_STORAGE_ACCOUNT=your-account-name
export AZURE_STORAGE_KEY=your-account-key
```

#### Google Cloud Storage
```bash
# Standard GCP environment variables (automatically detected)
export GOOGLE_APPLICATION_CREDENTIALS=/path/to/service-account.json
```

### Cloud Provider Credentials

The service supports both explicit credentials and cloud-native authentication:

- **AWS**: Environment variables, IAM roles, instance profiles, ECS task roles
- **Azure**: Environment variables, managed identities, service principals  
- **GCP**: Environment variables, service accounts, workload identity

### Credential Chain Priority

The service uses the following credential detection order:

1. **Environment Variables**: Standard provider environment variables (AWS_*, AZURE_*, GOOGLE_*)
2. **Cloud Provider Defaults**: IAM roles, managed identities, service accounts
3. **Fallback**: Manual configuration (maintained for backward compatibility)

This approach provides maximum compatibility with existing deployments while supporting modern cloud-native authentication patterns.

## Building

### For Local Development (Native)

```bash
cargo build --release
```

### For WASM/Cloudflare Workers

```bash
# Using worker-build
worker-build --release

# Or manually
cargo build --target wasm32-unknown-unknown --release
```

## Deployment

### Deploy to Cloudflare Workers

1. Configure your `wrangler.toml` (already included)

2. Set required secrets:

```bash
# For AWS S3
wrangler secret put AWS_ACCESS_KEY_ID
wrangler secret put AWS_SECRET_ACCESS_KEY
wrangler secret put AWS_REGION

# For Azure Blob Storage
wrangler secret put AZURE_STORAGE_ACCOUNT
wrangler secret put AZURE_STORAGE_KEY

# For Google Cloud Storage
wrangler secret put GOOGLE_APPLICATION_CREDENTIALS

# For Cloudflare R2
wrangler secret put AWS_ACCESS_KEY_ID   # R2 uses S3-compatible API
wrangler secret put AWS_SECRET_ACCESS_KEY
wrangler secret put AWS_ENDPOINT_URL    # R2 endpoint
```

3. Deploy:

```bash
wrangler deploy
```

### Running with Restate Locally

1. Start Restate runtime:

```bash
restate-server
```

2. Build and register the service:

```bash
cargo build --release
restate deployments register http://localhost:9080
```

## Usage

### API Request Format

The service exposes a single endpoint: `FileTransfer/transfer`

**Request Body:**

```json
{
  "url": "https://example.com/file.pdf",
  "destination_url": "s3://my-bucket/documents/file.pdf",
  "timeout_secs": 300,
  "content_type": "application/pdf"
}
```

**Response:**

```json
{
  "success": true,
  "destination_url": "s3://my-bucket/documents/file.pdf",
  "size_bytes": 1024000
}
```

### Supported Destination URL Formats

#### AWS S3
```
s3://bucket-name/path/to/file.pdf
```

#### Cloudflare R2
```
s3://bucket-name/path/to/file.pdf?endpoint=https://account-id.r2.cloudflarestorage.com
```

#### Azure Blob Storage
```
azure://container-name/path/to/file.pdf
azblob://container-name/path/to/file.pdf
```

#### Google Cloud Storage
```
gcs://bucket-name/path/to/file.pdf
gs://bucket-name/path/to/file.pdf
```

#### Memory (for testing)
```
memory://test-container/path/to/file.pdf
```

### Example: Using cURL

```bash
curl -X POST http://localhost:8080/FileTransfer/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://example.com/sample.pdf",
    "destination_url": "s3://my-bucket/uploads/sample.pdf",
    "timeout_secs": 300,
    "content_type": "application/pdf"
  }'
```

### Example: Using Rust Client

See `examples/client.rs` for complete examples:

```bash
cargo run --example client
```

The examples show how to:
- Transfer to AWS S3
- Transfer to Azure Blob Storage
- Transfer to Google Cloud Storage
- Transfer to Cloudflare R2

### Example: Using TypeScript/JavaScript

```typescript
const response = await fetch('http://localhost:8080/FileTransfer/transfer', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    url: 'https://example.com/file.pdf',
    destination_url: 's3://my-bucket/uploads/file.pdf',
    timeout_secs: 300,
    content_type: 'application/pdf',
  }),
});

const result = await response.json();
console.log(result);
```

## Configuration Options

### Timeout

The service supports both service-level and per-request timeouts:

- **Service-level default**: Set via `FILE_TRANSFER_TIMEOUT_SECS` environment variable (default: 300 seconds)
- **Per-request override**: Set `timeout_secs` in the request (0 = use service default)

```json
{
  "url": "https://example.com/large-file.zip",
  "destination_url": "s3://my-bucket/files/large-file.zip",
  "timeout_secs": 1800
}
```

### Content Type

The `content_type` parameter is optional but recommended. It sets the `Content-Type` header on the uploaded object, which affects how browsers and CDNs handle the file.

### Custom Endpoints

For S3-compatible storage, you can specify custom endpoints in two ways:

1. **Query parameter** (recommended for per-request customization):
   ```
   s3://bucket/path/file.pdf?endpoint=https://custom-endpoint.com
   ```

2. **Environment variable** (for global configuration):
   ```bash
   export AWS_ENDPOINT_URL=https://custom-endpoint.com
   ```

## Memory Efficiency

This service is designed to handle large files efficiently:

- **Streaming**: Files are streamed directly from download to upload without loading into memory
- **Chunked processing**: Data is processed in small chunks, keeping memory usage constant
- **No intermediate storage**: No temporary files are created

This means you can transfer files of any size (5MB to 5GB+) without running out of memory.

## Error Handling

The service returns appropriate error codes:

- `400 Bad Request`: Invalid request format or unsupported destination URL
- `500 Internal Server Error`: Download, upload, or authentication failure
- `200 OK`: Successful transfer

Error responses include descriptive messages:

```json
{
  "error": "Failed to download file: HTTP request failed with status: 404"
}
```

## Fault Tolerance

Thanks to Restate's durable execution:

- **Atomic operations**: Download and upload happen in a single atomic transaction
- **Automatic retries**: Failed operations are automatically retried
- **State persistence**: Progress is tracked and resumed on failures
- **No duplicate work**: Successfully completed operations aren't repeated on retry

## Testing

Run tests with:

```bash
cargo test
```

For integration tests with real storage:

```bash
# Set environment variables
export AWS_ACCESS_KEY_ID=...
export AWS_SECRET_ACCESS_KEY=...
export AWS_REGION=us-east-1

# Run tests
cargo test --features integration-tests
```

## Production Considerations

### Security

- Use environment variables or cloud-native authentication instead of hardcoded credentials
- Use IAM roles, managed identities, or service accounts when running in cloud environments
- Implement request authentication/authorization as needed
- Validate URLs before downloading (consider allow-listing domains)
- Set appropriate timeout limits to prevent resource exhaustion
- Consider implementing rate limiting

### Performance

- Service streams data directly, avoiding memory issues with large files
- Use CDN in front of storage for frequently accessed files
- Monitor and set appropriate timeout values based on expected file sizes
- Consider the network bandwidth between the service and both source and destination

### Monitoring

- Log all transfers with metadata (source URL, destination, size, duration)
- Track transfer success/failure rates
- Monitor transfer times and sizes
- Monitor storage costs and usage patterns
- Set up alerts for repeated failures

### Scalability

- Service is stateless and can be horizontally scaled
- Restate handles concurrency and ensures each transfer completes exactly once
- Consider storage provider rate limits and quotas
- Monitor bandwidth usage and costs

## Troubleshooting

### WASM Compilation Issues

If you encounter WASM compilation errors:

1. Ensure you have the wasm32-unknown-unknown target:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

2. Check that dependencies support WASM:
   ```bash
   cargo tree --target wasm32-unknown-unknown
   ```

### Storage Connection Issues

- Verify credentials are correct and have necessary permissions
- Check network connectivity to storage endpoints
- Ensure bucket/container exists and has proper permissions
- For S3-compatible storage, verify the endpoint URL format
- Check for any firewall or network security group restrictions

### Authentication Issues

- Verify environment variables are set correctly
- For cloud deployments, ensure roles/identities have correct permissions
- Check credential precedence (environment variables override IAM roles)
- Validate service account files are accessible and valid

### URL Format Issues

- Ensure destination URLs follow the supported formats
- Check that bucket/container names are valid for the storage provider
- Verify path doesn't start with `/` (it's added automatically)
- For custom endpoints, ensure the URL is properly formatted

### Large File Issues

The service is designed for large files, but if you encounter issues:

- Check available memory in your deployment environment
- Verify network stability for long-running transfers
- Consider increasing timeout values for very large files
- Monitor bandwidth utilization

## License

MIT

## Contributing

Contributions welcome! Please open an issue or PR.

## Roadmap

- [ ] Support for signed URLs and presigned uploads
- [ ] Progress callbacks and transfer status tracking
- [ ] Webhook notifications on completion
- [ ] Support for additional storage providers
- [ ] Batch transfer operations
- [ ] File validation and checksum verification