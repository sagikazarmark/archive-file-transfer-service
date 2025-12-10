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
        "destination_path": "documents/sample.pdf",
        "storage": {
            "type": "s3",
            "bucket": "my-bucket",
            "region": "us-east-1",
            "access_key_id": std::env::var("AWS_ACCESS_KEY_ID")?,
            "secret_access_key": std::env::var("AWS_SECRET_ACCESS_KEY")?,
        },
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
        println!("Transfer successful: {}", serde_json::to_string_pretty(&result)?);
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
        "destination_path": "images/uploaded.jpg",
        "storage": {
            "type": "azure",
            "container": "my-container",
            "account_name": "myaccount",
            "account_key": std::env::var("AZURE_ACCOUNT_KEY")?,
        },
        "content_type": "image/jpeg"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!("Transfer result: {}", serde_json::to_string_pretty(&result)?);

    Ok(())
}

/// Example: Transfer to Google Cloud Storage
#[allow(dead_code)]
async fn transfer_to_gcs() -> Result<()> {
    let restate_url = "http://localhost:8080";
    
    let request = json!({
        "url": "https://example.com/data.json",
        "destination_path": "data/uploaded.json",
        "storage": {
            "type": "gcs",
            "bucket": "my-gcs-bucket",
            "credential": std::env::var("GCS_CREDENTIAL")?,
        },
        "content_type": "application/json"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!("Transfer result: {}", serde_json::to_string_pretty(&result)?);

    Ok(())
}

/// Example: Transfer to Cloudflare R2 (S3-compatible)
#[allow(dead_code)]
async fn transfer_to_r2() -> Result<()> {
    let restate_url = "http://localhost:8080";
    
    let request = json!({
        "url": "https://example.com/video.mp4",
        "destination_path": "videos/uploaded.mp4",
        "storage": {
            "type": "s3",
            "bucket": "my-r2-bucket",
            "region": "auto",
            "access_key_id": std::env::var("R2_ACCESS_KEY_ID")?,
            "secret_access_key": std::env::var("R2_SECRET_ACCESS_KEY")?,
            "endpoint": format!(
                "https://{}.r2.cloudflarestorage.com",
                std::env::var("CLOUDFLARE_ACCOUNT_ID")?
            ),
        },
        "content_type": "video/mp4"
    });

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/FileTransfer/transfer", restate_url))
        .json(&request)
        .send()
        .await?;

    let result: serde_json::Value = response.json().await?;
    println!("Transfer result: {}", serde_json::to_string_pretty(&result)?);

    Ok(())
}
