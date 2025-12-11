use std::convert::TryFrom;

use anyhow::{Context as AnyhowContext, Result};
use opendal::{layers::LoggingLayer, Operator};
use restate_sdk::{
    context::Context,
    errors::{HandlerError, TerminalError},
    prelude::*,
    serde::Json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::common::{
    self, create_request, create_writer, filename_from_response, stream_file, RequestOptions,
};

/// Request to download a file from URL and save it to storage
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(example = example_download_request())]
pub struct DownloadRequest {
    /// URL to download from
    pub url: Url,
    /// Request options
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<RequestOptions>,
    /// Output options
    pub output: OutputOptions,
}

fn example_download_request() -> DownloadRequest {
    DownloadRequest {
        url: Url::parse("https://example.com/file.pdf").unwrap(),
        request: None,
        output: OutputOptions {
            url: Url::parse("https://example.com/file.pdf").unwrap(),
            base: common::OutputOptions {
                set_content_type: false,
                content_type: None,
            },
        },
    }
}

/// Request to transfer a file from URL to storage
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OutputOptions {
    /// URL to download from
    pub url: Url,
    #[serde(flatten)]
    base: common::OutputOptions,
}

/// Response from the transfer operation
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DownloadResponse {
    pub size: u64,
}

#[restate_sdk::service]
pub trait Downloader {
    async fn download(
        request: Json<DownloadRequest>,
    ) -> Result<Json<DownloadResponse>, HandlerError>;
}

pub struct DownloaderImpl {
    client: reqwest::Client,
}

impl DownloaderImpl {
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl Downloader for DownloaderImpl {
    async fn download(
        &self,
        ctx: Context<'_>,
        request: Json<DownloadRequest>,
    ) -> Result<Json<DownloadResponse>, HandlerError> {
        let request = request.into_inner();

        // Stream file directly from URL to storage in a single atomic operation
        let size = ctx
            .run(|| {
                let url = request.url.clone();
                let options = request.request.clone();
                let output = request.output.clone();

                async move {
                    let request = create_request(&self.client, url, options)
                        .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))?;

                    let response = request
                        .send()
                        .await
                        .context("Failed to send HTTP request")?;

                    if !response.status().is_success() {
                        return Err(anyhow::anyhow!(
                            "HTTP request failed with status: {}",
                            response.status()
                        )
                        .into());
                    }

                    let filename;

                    let mut output_url = output.url.clone();

                    if output_url.path().is_empty() || output_url.path().ends_with("/") {
                        filename = filename_from_response(&response)?;
                    } else {
                        filename = output_url
                            .path_segments()
                            .and_then(|s| s.last())
                            .map(String::from)
                            .unwrap_or_else(|| "download".to_string());

                        output_url
                            .path_segments_mut()
                            .map_err(|_| "cannot modify path")?
                            .pop();
                    }

                    let operator = Operator::from_uri(output_url.to_string())
                        .context("Failed to create operator from config")?
                        .layer(LoggingLayer::default());

                    let writer =
                        create_writer(&operator, response.headers(), filename, Some(output.base))
                            .await?;

                    let stream = response.bytes_stream();

                    stream_file(stream, writer)
                        .await
                        .map_err(|e| HandlerError::from(TerminalError::new(e.to_string())))
                }
            })
            .await?;

        Ok(Json(DownloadResponse { size }))
    }
}
