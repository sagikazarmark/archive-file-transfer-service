use anyhow::Result;
use serde_json::json;

/// Example: Transfer a file to S3
#[tokio::main]
async fn main() -> Result<()> {
    // Restate client endpoint
    let restate_url = "http://localhost:8080";

    // Create transfer request with custom timeout (10 minutes for large files)
    let request = json!({
        "url": "https://example.com/sample.pdf",
        "destination_url": "s3://my-bucket/documents/sample.pdf",
        "timeout_secs": 600,  // 10 minutes - overrides service default
        "content_type": "application/pdf"
    });

    // Call the Restate service
    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    if response.status().is_success() {
        let result: serde_json::Value = response.json().await?;
        println!(
            "Transfer successful: {}",
            serde_json::to_string_pretty(&result)?
        );
    } else {
        eprintln!("Transfer failed: {}", response.status());
        eprintln!("Response: {}", response.text().await?);
    }

    Ok(())
}

/// Example: Transfer to Azure Blob Storage
#[allow(dead_code)]
async fn transfer_to_azure() -> Result<()> {
    let restate_url = "http://localhost:8080";

    let request = json!({
        "url": "https://example.com/image.jpg",
        "destination_url": "azure://my-container/images/uploaded.jpg",
        "timeout_secs": 0,  // Use service default timeout
        "content_type": "image/jpeg"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!(
        "Transfer result: {}",
        serde_json::to_string_pretty(&result)?
    );

    Ok(())
}

/// Example: Transfer to Google Cloud Storage
#[allow(dead_code)]
async fn transfer_to_gcs() -> Result<()> {
    let restate_url = "http://localhost:8080";

    let request = json!({
        "url": "https://example.com/data.json",
        "destination_url": "gcs://my-gcs-bucket/data/uploaded.json",
        "content_type": "application/json"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!(
        "Transfer result: {}",
        serde_json::to_string_pretty(&result)?
    );

    Ok(())
}

/// Example: Transfer to Cloudflare R2 (S3-compatible)
#[allow(dead_code)]
async fn transfer_to_r2() -> Result<()> {
    let restate_url = "http://localhost:8080";

    let request = json!({
        "url": "https://example.com/video.mp4",
        "destination_url": format!(
            "s3://my-r2-bucket/videos/uploaded.mp4?endpoint=https://{}.r2.cloudflarestorage.com",
            std::env::var("CLOUDFLARE_ACCOUNT_ID")?
        ),
        "content_type": "video/mp4"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!(
        "Transfer result: {}",
        serde_json::to_string_pretty(&result)?
    );

    Ok(())
}

/// Example: Transfer with default timeout (uses service configuration)
#[allow(dead_code)]
async fn transfer_with_default_timeout() -> Result<()> {
    let restate_url = "http://localhost:8080";

    // When timeout_secs is 0 or omitted, uses the service default
    // Service default can be set via FILE_TRANSFER_TIMEOUT_SECS environment variable
    let request = json!({
        "url": "https://example.com/document.pdf",
        "destination_url": "s3://my-bucket/docs/document.pdf",
        // timeout_secs: 0,  // Optional - defaults to 0 (use service default)
        "content_type": "application/pdf"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!(
        "Transfer result: {}",
        serde_json::to_string_pretty(&result)?
    );

    Ok(())
}
