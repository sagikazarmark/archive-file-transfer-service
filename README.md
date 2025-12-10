# File Transfer Restate Service

A Restate service written in Rust that downloads files from URLs and uploads them to object storage (S3, Azure Blob, GCS, or any S3-compatible storage like Cloudflare R2). Compiles to WebAssembly for deployment on Cloudflare Workers.

## Features

- ✅ Download files from any HTTP/HTTPS URL
- ✅ Upload to multiple storage backends:
  - AWS S3
  - Azure Blob Storage
  - Google Cloud Storage
  - S3-compatible storage (e.g., Cloudflare R2, MinIO, DigitalOcean Spaces)
- ✅ Unified object storage abstraction via OpenDAL
- ✅ Compiles to WebAssembly (wasm32-unknown-unknown)
- ✅ Deployable to Cloudflare Workers
- ✅ Durable execution via Restate
- ✅ Type-safe configuration
- ✅ Configurable timeouts and content types

## Architecture

This service uses:
- **Restate SDK**: For durable, reliable service execution
- **OpenDAL**: Universal object storage abstraction supporting all major providers
- **Reqwest**: HTTP client with WASM support
- **Worker**: Cloudflare Workers runtime for Rust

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

# For Azure Blob Storage
wrangler secret put AZURE_ACCOUNT_KEY

# For Google Cloud Storage
wrangler secret put GCS_CREDENTIAL

# For Cloudflare R2
wrangler secret put R2_ACCESS_KEY_ID
wrangler secret put R2_SECRET_ACCESS_KEY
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
  "destination_path": "documents/file.pdf",
  "storage": {
    "type": "s3",
    "bucket": "my-bucket",
    "region": "us-east-1",
    "access_key_id": "AKIAIOSFODNN7EXAMPLE",
    "secret_access_key": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
  },
  "timeout_secs": 300,
  "content_type": "application/pdf"
}
```

**Response:**

```json
{
  "success": true,
  "destination_path": "documents/file.pdf",
  "size_bytes": 1024000,
  "storage_url": "https://my-bucket.s3.us-east-1.amazonaws.com/documents/file.pdf"
}
```

### Storage Configuration Examples

#### AWS S3

```json
{
  "type": "s3",
  "bucket": "my-bucket",
  "region": "us-east-1",
  "access_key_id": "AKIAIOSFODNN7EXAMPLE",
  "secret_access_key": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
}
```

#### Cloudflare R2

```json
{
  "type": "s3",
  "bucket": "my-r2-bucket",
  "region": "auto",
  "access_key_id": "your-r2-access-key-id",
  "secret_access_key": "your-r2-secret-access-key",
  "endpoint": "https://your-account-id.r2.cloudflarestorage.com"
}
```

#### Azure Blob Storage

```json
{
  "type": "azure",
  "container": "my-container",
  "account_name": "myaccount",
  "account_key": "your-account-key"
}
```

#### Google Cloud Storage

```json
{
  "type": "gcs",
  "bucket": "my-gcs-bucket",
  "credential": "your-service-account-json"
}
```

### Example: Using cURL

```bash
curl -X POST http://localhost:8080/FileTransfer/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://example.com/sample.pdf",
    "destination_path": "uploads/sample.pdf",
    "storage": {
      "type": "s3",
      "bucket": "my-bucket",
      "region": "us-east-1",
      "access_key_id": "AKIAIOSFODNN7EXAMPLE",
      "secret_access_key": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
    },
    "timeout_secs": 300,
    "content_type": "application/pdf"
  }'
```

### Example: Using Rust Client

See `examples/client.rs` for complete examples:

```bash
cargo run --example client
```

### Example: Using TypeScript/JavaScript

```typescript
const response = await fetch('http://localhost:8080/FileTransfer/transfer', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    url: 'https://example.com/file.pdf',
    destination_path: 'uploads/file.pdf',
    storage: {
      type: 's3',
      bucket: 'my-bucket',
      region: 'us-east-1',
      access_key_id: process.env.AWS_ACCESS_KEY_ID,
      secret_access_key: process.env.AWS_SECRET_ACCESS_KEY,
    },
    timeout_secs: 300,
    content_type: 'application/pdf',
  }),
});

const result = await response.json();
console.log(result);
```

## Configuration

### Timeout

The `timeout_secs` parameter controls how long to wait for the download. Default is 300 seconds (5 minutes).

### Content Type

The `content_type` parameter is optional but recommended. It sets the `Content-Type` header on the uploaded object, which affects how browsers and CDNs handle the file.

## Error Handling

The service returns appropriate error codes:

- `400 Bad Request`: Invalid request format
- `500 Internal Server Error`: Download or upload failure
- `200 OK`: Successful transfer

Error responses include descriptive messages:

```json
{
  "error": "Failed to download file: HTTP request failed with status: 404"
}
```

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

# Run tests
cargo test --features integration-tests
```

## Production Considerations

### Security

- Store credentials in environment variables or secrets management
- Use IAM roles when running in cloud environments
- Implement request authentication/authorization
- Validate URLs before downloading (allow-list domains)
- Set appropriate timeout limits

### Performance

- For large files, consider streaming to avoid memory issues
- Use CDN in front of storage for frequently accessed files
- Monitor and set appropriate timeout values
- Consider implementing retry logic for failed downloads

### Monitoring

- Log all transfers with metadata
- Track transfer times and sizes
- Monitor storage costs
- Set up alerts for failures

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

- Verify credentials are correct
- Check network connectivity to storage endpoints
- Ensure bucket/container exists and has proper permissions
- For S3-compatible storage, verify the endpoint URL

### Memory Issues with Large Files

For very large files, you may need to implement streaming:

1. Stream download in chunks
2. Upload in multipart mode
3. Use temporary disk storage if needed

## License

MIT

## Contributing

Contributions welcome! Please open an issue or PR.
