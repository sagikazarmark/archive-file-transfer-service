use anyhow::{Context as AnyhowContext, Result};
use opendal::Operator;
use reqwest::Response;
use restate_sdk::{
    context::Context,
    errors::{HandlerError, TerminalError},
    prelude::*,
    serde::Json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use url::Url;

use crate::common::{
    self, create_request, create_writer, filename_from_response, stream_file, DownloadResponse,
    PosixPath, RequestOptions,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<OutputOptions>,
}

fn example_download_request() -> DownloadRequest {
    DownloadRequest {
        url: Url::parse("https://example.com/file.pdf").unwrap(),
        request: None,
        output: None,
    }
}

/// Output options for a downloaded file
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct OutputOptions {
    /// Path to save the file to
    #[schemars(length(min = 1))]
    pub path: Option<PosixPath>,
    #[serde(flatten)]
    base: common::OutputOptions,
}

#[restate_sdk::service]
pub trait Downloader {
    async fn download(
        request: Json<DownloadRequest>,
    ) -> Result<Json<DownloadResponse>, HandlerError>;
}

pub struct DownloaderImpl {
    client: reqwest::Client,
    operator: Operator,
}

impl DownloaderImpl {
    pub fn new(client: reqwest::Client, operator: Operator) -> Self {
        Self { client, operator }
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
                    let request = create_request(&self.client, url.clone(), options)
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

                    let filepath =
                        resolve_filepath(output.clone().and_then(|o| o.path), &response)?;

                    let writer = create_writer(
                        &self.operator,
                        response.headers(),
                        filepath,
                        output.and_then(|o| Some(o.base)),
                    )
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

fn resolve_filepath(path: Option<PosixPath>, response: &Response) -> Result<String> {
    let Some(path) = path else {
        return filename_from_response(response);
    };

    let unix_path = path.as_unix_path();
    let has_trailing_slash = unix_path.to_string().ends_with('/');
    let normalized = unix_path.normalize();

    if has_trailing_slash || normalized.to_string().is_empty() {
        let filename = filename_from_response(response)?;

        Ok(normalized.join(filename).to_string())
    } else {
        Ok(normalized.to_string())
    }
}
