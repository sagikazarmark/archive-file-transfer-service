//! Example demonstrating both service implementations:
//! 1. URL-based service that creates operators from destination URLs
//! 2. Path-only service with pre-configured operators

use anyhow::Result;
use opendal::{services, Operator};
use restate_sdk::serde::Json;
use std::env;
use url::Url;

use file_transfer_service::{
    DownloadRequest, DownloadServiceImpl, PathOnlyDownloadRequest, PathOnlyDownloadServiceImpl,
};

/// Example 1: URL-based service (current implementation)
/// This service creates the OpenDAL operator from the destination URL
async fn example_url_based_service() -> Result<()> {
    println!("=== URL-Based Service Example ===");

    // Create the service with default configuration
    let service = DownloadServiceImpl::with_defaults()?;

    // Create a download request with full destination URL
    let request = Json(DownloadRequest {
        url: Url::parse("https://httpbin.org/json")?,
        path: "downloads/test-file.json".to_string().into(),
        destination_url: "s3://my-bucket/uploads/test-file.json".to_string(),
        timeout_secs: 30,
        content_type: Some("application/json".to_string()),
    });

    println!("Downloading from: {}", request.0.url);
    println!("Saving to: {}", request.0.destination_url);

    // Note: In a real Restate service, you would have a Context
    // For this example, we're showing the structure
    // let response = service.download(ctx, request).await?;
    // println!("Success: {}, Size: {} bytes", response.success, response.size_bytes);

    Ok(())
}

/// Example 2: Path-only service with injected S3 operator
async fn example_path_only_service_s3() -> Result<()> {
    println!("\n=== Path-Only Service Example (S3) ===");

    // Pre-configure an S3 operator
    let s3_builder = services::S3::default()
        .bucket("my-bucket")
        .region("us-east-1")
        .access_key_id(&env::var("AWS_ACCESS_KEY_ID").unwrap_or_default())
        .secret_access_key(&env::var("AWS_SECRET_ACCESS_KEY").unwrap_or_default());

    let operator = Operator::new(s3_builder)?.finish();

    // Create the path-only service with the pre-configured operator
    let service = PathOnlyDownloadServiceImpl::with_defaults(operator)?;

    // Create a download request with only the path (no full URL)
    let request = Json(PathOnlyDownloadRequest {
        url: Url::parse("https://httpbin.org/json")?,
        path: "uploads/test-file.json".to_string(), // Just the path within the bucket
        timeout_secs: 30,
        content_type: Some("application/json".to_string()),
    });

    println!("Downloading from: {}", request.0.url);
    println!("Saving to path: {}", request.0.path);

    // Note: In a real Restate service, you would have a Context
    // let response = service.download_to_path(ctx, request).await?;
    // println!("Success: {}, Size: {} bytes", response.success, response.size_bytes);

    Ok(())
}

/// Example 3: Path-only service with injected Azure Blob operator
async fn example_path_only_service_azure() -> Result<()> {
    println!("\n=== Path-Only Service Example (Azure Blob) ===");

    // Pre-configure an Azure Blob operator
    let azure_builder = services::Azblob::default()
        .container("my-container")
        .account_name(&env::var("AZURE_STORAGE_ACCOUNT").unwrap_or_default())
        .account_key(&env::var("AZURE_STORAGE_KEY").unwrap_or_default());

    let operator = Operator::new(azure_builder)?.finish();

    // Create the path-only service with the pre-configured operator
    let service = PathOnlyDownloadServiceImpl::from_env(operator)?;

    // Create a download request
    let request = Json(PathOnlyDownloadRequest {
        url: Url::parse("https://httpbin.org/bytes/1024")?,
        path: "uploads/binary-file.bin".to_string(),
        timeout_secs: 60,
        content_type: None,
    });

    println!("Downloading from: {}", request.0.url);
    println!("Saving to path: {}", request.0.path);

    Ok(())
}

/// Example 4: Multiple operators with the same service interface
async fn example_multiple_operators() -> Result<()> {
    println!("\n=== Multiple Operators Example ===");

    // Create operators for different storage backends
    let s3_operator = {
        let builder = services::S3::default()
            .bucket("s3-bucket")
            .region("us-west-2");
        Operator::new(builder)?.finish()
    };

    let memory_operator = {
        let builder = services::Memory::default();
        Operator::new(builder)?.finish()
    };

    let gcs_operator = {
        let builder = services::Gcs::default()
            .bucket("gcs-bucket")
            .credential(&env::var("GOOGLE_APPLICATION_CREDENTIALS").unwrap_or_default());
        Operator::new(builder)?.finish()
    };

    // Create services for each operator
    let _s3_service = PathOnlyDownloadServiceImpl::with_defaults(s3_operator)?;
    let _memory_service = PathOnlyDownloadServiceImpl::with_defaults(memory_operator)?;
    let _gcs_service = PathOnlyDownloadServiceImpl::with_defaults(gcs_operator)?;

    println!("Created services for S3, Memory, and GCS storage backends");
    println!("Each service works with the same interface but different storage systems");

    // You could use any of these services with the same request format
    let _request = Json(PathOnlyDownloadRequest {
        url: Url::parse("https://httpbin.org/json")?,
        path: "data/sample.json".to_string(),
        timeout_secs: 0, // Use default
        content_type: Some("application/json".to_string()),
    });

    // All services use the same interface:
    // let s3_response = s3_service.download_to_path(ctx, request.clone()).await?;
    // let memory_response = memory_service.download_to_path(ctx, request.clone()).await?;
    // let gcs_response = gcs_service.download_to_path(ctx, request.clone()).await?;

    Ok(())
}

/// Comparison of the two approaches
fn comparison_summary() {
    println!("\n=== Comparison Summary ===");
    println!();
    println!("URL-Based Service (DownloadServiceImpl):");
    println!("  ✓ Flexible - can work with any storage backend");
    println!("  ✓ Self-contained - creates operators internally");
    println!("  ✓ Supports multiple storage types in one service");
    println!("  ✗ Less efficient - creates new operator for each request");
    println!("  ✗ More complex request format (full destination URL)");
    println!();
    println!("Path-Only Service (PathOnlyDownloadServiceImpl):");
    println!("  ✓ More efficient - reuses pre-configured operator");
    println!("  ✓ Simpler request format (just path)");
    println!("  ✓ Better for single-backend deployments");
    println!("  ✓ Operator can be configured once with optimal settings");
    println!("  ✗ Limited to one storage backend per service instance");
    println!("  ✗ Requires external operator configuration");
    println!();
    println!("Use Cases:");
    println!("  - URL-based: Multi-tenant systems, flexible storage routing");
    println!("  - Path-only: Single-tenant systems, high-performance scenarios");
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Run examples (note: these won't actually execute HTTP requests in this demo)
    example_url_based_service().await?;
    example_path_only_service_s3().await?;
    example_path_only_service_azure().await?;
    example_multiple_operators().await?;

    comparison_summary();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use opendal::services;

    #[tokio::test]
    async fn test_service_creation() -> Result<()> {
        // Test URL-based service creation
        let url_service = DownloadServiceImpl::with_defaults()?;
        assert!(true); // Service created successfully

        // Test path-only service creation
        let memory_operator = Operator::new(services::Memory::default())?.finish();
        let path_service = PathOnlyDownloadServiceImpl::with_defaults(memory_operator)?;
        assert!(true); // Service created successfully

        Ok(())
    }

    #[test]
    fn test_request_structures() {
        // Test URL-based request
        let url_request = DownloadRequest {
            url: Url::parse("https://example.com/file.txt").unwrap(),
            path: "download.txt".to_string(),
            destination_url: "s3://bucket/file.txt".to_string(),
            timeout_secs: 30,
            content_type: Some("text/plain".to_string()),
        };
        assert_eq!(url_request.timeout_secs, 30);

        // Test path-only request
        let path_request = PathOnlyDownloadRequest {
            url: Url::parse("https://example.com/file.txt").unwrap(),
            path: "file.txt".to_string(),
            timeout_secs: 60,
            content_type: Some("text/plain".to_string()),
        };
        assert_eq!(path_request.timeout_secs, 60);
        assert_eq!(path_request.path, "file.txt");
    }
}
