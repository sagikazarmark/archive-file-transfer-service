use anyhow::Result;
use serde_json::json;

/// Example: Transfer a file to S3
#[tokio::main]
async fn main() -> Result<()> {
    // Restate client endpoint
    let restate_url = "http://localhost:8080";

    // Create transfer request
    let request = json!({
        "url": "https://example.com/sample.pdf",
        "destination_url": "s3://my-bucket/documents/sample.pdf",
        "timeout_secs": 300,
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
