//! # Environment Variables Demo
//!
//! This example demonstrates how the new `create_operator` function automatically
//! picks up environment variables for different storage providers, providing
//! better credential chain support while maintaining backward compatibility.

use anyhow::Result;
use file_transfer_service::{
    create_operator, parse_storage_url, DownloadRequest, DownloadServiceImpl,
};
use std::env;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    // Enable logging to see what's happening
    tracing_subscriber::fmt::init();

    println!("🚀 Environment Variables Demo for File Transfer Service\n");

    // Demo 1: Memory storage (no credentials needed)
    demo_memory_storage().await?;

    // Demo 2: S3 with environment variables
    demo_s3_with_env_vars().await?;

    // Demo 3: Azure with environment variables
    demo_azure_with_env_vars().await?;

    // Demo 4: GCS with environment variables
    demo_gcs_with_env_vars().await?;

    // Demo 5: Custom endpoints
    demo_custom_endpoints().await?;

    // Demo 6: Full download workflow
    demo_full_workflow().await?;

    Ok(())
}

async fn demo_memory_storage() -> Result<()> {
    println!("📦 Demo 1: Memory Storage (no environment variables needed)");

    let destination_url = "memory://test-bucket/demo-file.txt";
    let destination = parse_storage_url(destination_url)?;

    println!("  Destination: {}", destination_url);
    println!("  Storage Type: {:?}", destination.storage_type);
    println!("  Bucket/Container: {}", destination.bucket_or_container);
    println!("  Path: {}", destination.path);

    // Create operator - this will use the new from_iter approach
    let operator = create_operator(&destination)?;

    // Test basic operations
    let test_data = "Hello, World!";
    operator
        .write("demo-file.txt", test_data.as_bytes())
        .await?;
    let read_data = operator.read("demo-file.txt").await?;

    println!(
        "  ✅ Successfully wrote and read data: {}",
        String::from_utf8_lossy(&read_data.to_bytes())
    );
    println!();

    Ok(())
}

async fn demo_s3_with_env_vars() -> Result<()> {
    println!("☁️  Demo 2: S3 with Environment Variables");

    // Show current environment variables (without exposing secrets)
    println!("  Environment Variables Detected:");
    if env::var("AWS_ACCESS_KEY_ID").is_ok() {
        println!("    ✅ AWS_ACCESS_KEY_ID is set");
    } else {
        println!("    ❌ AWS_ACCESS_KEY_ID not set");
    }

    if env::var("AWS_SECRET_ACCESS_KEY").is_ok() {
        println!("    ✅ AWS_SECRET_ACCESS_KEY is set");
    } else {
        println!("    ❌ AWS_SECRET_ACCESS_KEY not set");
    }

    if let Ok(region) = env::var("AWS_REGION") {
        println!("    ✅ AWS_REGION is set to: {}", region);
    } else {
        println!("    ❌ AWS_REGION not set");
    }

    if let Ok(endpoint) = env::var("AWS_ENDPOINT_URL") {
        println!("    ✅ AWS_ENDPOINT_URL is set to: {}", endpoint);
    } else {
        println!("    ℹ️  AWS_ENDPOINT_URL not set (using default)");
    }

    let destination_url = "s3://demo-bucket/path/to/file.txt";
    let destination = parse_storage_url(destination_url)?;

    println!("  Destination URL: {}", destination_url);

    // Attempt to create operator - this will automatically use environment variables
    match create_operator(&destination) {
        Ok(_) => println!("  ✅ Successfully created S3 operator using environment variables!"),
        Err(e) => println!(
            "  ⚠️  Failed to create S3 operator: {} (this is expected without real credentials)",
            e
        ),
    }

    println!();
    Ok(())
}

async fn demo_azure_with_env_vars() -> Result<()> {
    println!("☁️  Demo 3: Azure Blob Storage with Environment Variables");

    println!("  Environment Variables Detected:");
    if let Ok(account) = env::var("AZURE_STORAGE_ACCOUNT") {
        println!("    ✅ AZURE_STORAGE_ACCOUNT is set to: {}", account);
    } else {
        println!("    ❌ AZURE_STORAGE_ACCOUNT not set");
    }

    if env::var("AZURE_STORAGE_KEY").is_ok() {
        println!("    ✅ AZURE_STORAGE_KEY is set");
    } else {
        println!("    ❌ AZURE_STORAGE_KEY not set");
    }

    let destination_url = "azure://demo-container/path/to/file.txt";
    let destination = parse_storage_url(destination_url)?;

    println!("  Destination URL: {}", destination_url);

    match create_operator(&destination) {
        Ok(_) => println!("  ✅ Successfully created Azure operator using environment variables!"),
        Err(e) => println!(
            "  ⚠️  Failed to create Azure operator: {} (this is expected without real credentials)",
            e
        ),
    }

    println!();
    Ok(())
}

async fn demo_gcs_with_env_vars() -> Result<()> {
    println!("☁️  Demo 4: Google Cloud Storage with Environment Variables");

    println!("  Environment Variables Detected:");
    if let Ok(creds) = env::var("GOOGLE_APPLICATION_CREDENTIALS") {
        println!("    ✅ GOOGLE_APPLICATION_CREDENTIALS is set to: {}", creds);
    } else {
        println!("    ❌ GOOGLE_APPLICATION_CREDENTIALS not set");
    }

    let destination_url = "gcs://demo-bucket/path/to/file.txt";
    let destination = parse_storage_url(destination_url)?;

    println!("  Destination URL: {}", destination_url);

    match create_operator(&destination) {
        Ok(_) => println!("  ✅ Successfully created GCS operator using environment variables!"),
        Err(e) => println!(
            "  ⚠️  Failed to create GCS operator: {} (this is expected without real credentials)",
            e
        ),
    }

    println!();
    Ok(())
}

async fn demo_custom_endpoints() -> Result<()> {
    println!("🔧 Demo 5: Custom Endpoints (e.g., MinIO, R2, etc.)");

    // Example with custom endpoint in URL
    let destination_url = "s3://demo-bucket/file.txt?endpoint=https://minio.example.com";
    let destination = parse_storage_url(destination_url)?;

    println!("  Destination URL: {}", destination_url);
    println!("  Custom Endpoint: {:?}", destination.endpoint);

    match create_operator(&destination) {
        Ok(_) => println!("  ✅ Successfully created operator with custom endpoint!"),
        Err(e) => println!(
            "  ⚠️  Failed to create operator: {} (this is expected without real credentials)",
            e
        ),
    }

    println!();
    Ok(())
}

async fn demo_full_workflow() -> Result<()> {
    println!("🎯 Demo 6: Full Download Workflow with Memory Storage");

    // Create a service instance
    let service = DownloadServiceImpl::from_env()?;

    // This would normally download from a real URL, but we'll simulate it
    let request = DownloadRequest {
        url: "https://httpbin.org/json".to_string(),
        destination_url: "memory://demo-bucket/downloaded-file.json".to_string(),
        timeout_secs: 30,
        content_type: Some("application/json".to_string()),
    };

    println!("  Download Request:");
    println!("    Source URL: {}", request.url);
    println!("    Destination: {}", request.destination_url);
    println!("    Timeout: {} seconds", request.timeout_secs);
    println!("    Content Type: {:?}", request.content_type);

    // Parse the destination to show the new functionality
    let destination = parse_storage_url(&request.destination_url)?;
    let operator = create_operator(&destination)?;

    println!("  ✅ Successfully created operator for destination!");
    println!("    Storage Type: {:?}", destination.storage_type);
    println!("    Bucket/Container: {}", destination.bucket_or_container);
    println!("    Path: {}", destination.path);

    // Test a simple write to verify the operator works
    let test_content = r#"{"message": "This demonstrates the new environment variable support!"}"#;
    operator
        .write(&destination.path, test_content.as_bytes())
        .await?;

    // Read it back
    let read_content = operator.read(&destination.path).await?;
    println!("  ✅ Successfully wrote and read test content!");
    println!(
        "    Content: {}",
        String::from_utf8_lossy(&read_content.to_bytes())
    );

    println!();
    Ok(())
}

/// Helper function to demonstrate environment variable setup
#[allow(dead_code)]
fn demonstrate_env_var_setup() {
    println!("🔧 Environment Variable Setup Examples:\n");

    println!("For AWS S3:");
    println!("export AWS_ACCESS_KEY_ID=\"your-access-key\"");
    println!("export AWS_SECRET_ACCESS_KEY=\"your-secret-key\"");
    println!("export AWS_REGION=\"us-east-1\"");
    println!("# Optional: for S3-compatible services");
    println!("export AWS_ENDPOINT_URL=\"https://s3.custom-domain.com\"");
    println!();

    println!("For Azure Blob Storage:");
    println!("export AZURE_STORAGE_ACCOUNT=\"yourstorageaccount\"");
    println!("export AZURE_STORAGE_KEY=\"your-account-key\"");
    println!();

    println!("For Google Cloud Storage:");
    println!("export GOOGLE_APPLICATION_CREDENTIALS=\"/path/to/service-account.json\"");
    println!();

    println!("For MinIO or other S3-compatible services:");
    println!("export AWS_ACCESS_KEY_ID=\"minio-access-key\"");
    println!("export AWS_SECRET_ACCESS_KEY=\"minio-secret-key\"");
    println!("export AWS_ENDPOINT_URL=\"https://minio.yourdomain.com\"");
    println!("export AWS_REGION=\"us-east-1\"  # Required for S3 compatibility");
    println!();

    println!("The service will automatically detect and use these credentials!");
}
