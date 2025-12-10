# Quick Start Guide

Get up and running with the File Transfer Service in 5 minutes.

## Step 1: Prerequisites

Install required tools:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install Docker and Docker Compose (for local development)
# Follow instructions at: https://docs.docker.com/get-docker/
```

## Step 2: Clone and Build

```bash
# Clone the repository
git clone <your-repo-url>
cd file-transfer-service

# Build the project
cargo build --release
```

## Step 3: Start Local Infrastructure

Start Restate and MinIO (local S3-compatible storage):

```bash
docker-compose up -d
```

Wait for services to be healthy:

```bash
docker-compose ps
```

## Step 4: Register the Service

```bash
# The service will be automatically available at the built binary
# Register it with Restate
restate deployments register http://localhost:9080
```

## Step 5: Test the Service

Create a test file to transfer:

```bash
# Use MinIO (already running from docker-compose)
curl -X POST http://localhost:8080/FileTransfer/transfer \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://httpbin.org/image/png",
    "destination_path": "images/test.png",
    "storage": {
      "type": "s3",
      "bucket": "test-bucket",
      "region": "us-east-1",
      "access_key_id": "minioadmin",
      "secret_access_key": "minioadmin",
      "endpoint": "http://minio:9000"
    },
    "timeout_secs": 60,
    "content_type": "image/png"
  }'
```

## Step 6: Verify the Transfer

Check MinIO console to see your file:

1. Open http://localhost:9001 in your browser
2. Login with username: `minioadmin`, password: `minioadmin`
3. Navigate to the `test-bucket`
4. You should see `images/test.png`

## Next Steps

### Deploy to Cloudflare Workers

1. Install Wrangler:
   ```bash
   npm install -g wrangler
   ```

2. Login to Cloudflare:
   ```bash
   wrangler login
   ```

3. Build for WASM:
   ```bash
   make build-wasm
   ```

4. Deploy:
   ```bash
   wrangler deploy
   ```

### Use with Production Storage

#### AWS S3

1. Set environment variables:
   ```bash
   export AWS_ACCESS_KEY_ID=your-key
   export AWS_SECRET_ACCESS_KEY=your-secret
   ```

2. Make request with S3 configuration:
   ```bash
   curl -X POST http://localhost:8080/FileTransfer/transfer \
     -H "Content-Type: application/json" \
     -d '{
       "url": "https://example.com/file.pdf",
       "destination_path": "uploads/file.pdf",
       "storage": {
         "type": "s3",
         "bucket": "my-production-bucket",
         "region": "us-east-1",
         "access_key_id": "'$AWS_ACCESS_KEY_ID'",
         "secret_access_key": "'$AWS_SECRET_ACCESS_KEY'"
       }
     }'
   ```

#### Cloudflare R2

1. Get R2 credentials from Cloudflare dashboard
2. Make request with R2 configuration:
   ```bash
   curl -X POST http://localhost:8080/FileTransfer/transfer \
     -H "Content-Type: application/json" \
     -d '{
       "url": "https://example.com/file.pdf",
       "destination_path": "uploads/file.pdf",
       "storage": {
         "type": "s3",
         "bucket": "my-r2-bucket",
         "region": "auto",
         "access_key_id": "your-r2-key",
         "secret_access_key": "your-r2-secret",
         "endpoint": "https://your-account-id.r2.cloudflarestorage.com"
       }
     }'
   ```

### Integration Examples

See `examples/client.rs` for integration examples in Rust.

For TypeScript/JavaScript integrations, see the main README.

## Common Issues

### Service Not Responding

Check Restate logs:
```bash
docker-compose logs restate
```

### Upload Fails

1. Verify storage credentials
2. Check bucket/container exists
3. Verify network connectivity
4. Check Restate logs for detailed error messages

### WASM Build Fails

Ensure you have the WASM target installed:
```bash
rustup target add wasm32-unknown-unknown
```

## Clean Up

Stop all services:
```bash
docker-compose down -v
```

## Getting Help

- Check the [README.md](README.md) for detailed documentation
- Review [examples/client.rs](examples/client.rs) for usage examples
- Check Restate documentation: https://docs.restate.dev
