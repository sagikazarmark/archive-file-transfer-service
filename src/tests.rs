#[cfg(test)]
mod tests {
    use crate::{create_operator, generate_storage_url, DownloadRequest, StorageConfig};
    use serde_json;

    #[test]
    fn test_storage_config_s3_serialization() {
        let config = StorageConfig::S3 {
            bucket: "test-bucket".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: "test-key".to_string(),
            secret_access_key: "test-secret".to_string(),
            endpoint: None,
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: StorageConfig = serde_json::from_str(&json).unwrap();

        match deserialized {
            StorageConfig::S3 { bucket, region, .. } => {
                assert_eq!(bucket, "test-bucket");
                assert_eq!(region, "us-east-1");
            }
            _ => panic!("Wrong storage type"),
        }
    }

    #[test]
    fn test_storage_config_azure_serialization() {
        let config = StorageConfig::Azure {
            container: "test-container".to_string(),
            account_name: "testaccount".to_string(),
            account_key: "test-key".to_string(),
        };

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: StorageConfig = serde_json::from_str(&json).unwrap();

        match deserialized {
            StorageConfig::Azure {
                container,
                account_name,
                ..
            } => {
                assert_eq!(container, "test-container");
                assert_eq!(account_name, "testaccount");
            }
            _ => panic!("Wrong storage type"),
        }
    }

    #[test]
    fn test_transfer_request_deserialization() {
        let json = r#"{
            "url": "https://example.com/file.pdf",
            "destination_path": "uploads/file.pdf",
            "storage": {
                "type": "s3",
                "bucket": "my-bucket",
                "region": "us-east-1",
                "access_key_id": "test-key",
                "secret_access_key": "test-secret"
            },
            "timeout_secs": 300,
            "content_type": "application/pdf"
        }"#;

        let request: DownloadRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.url, "https://example.com/file.pdf");
        assert_eq!(request.destination_path, "uploads/file.pdf");
        assert_eq!(request.timeout_secs, 300);
        assert_eq!(request.content_type, Some("application/pdf".to_string()));
    }

    #[test]
    fn test_transfer_request_with_defaults() {
        let json = r#"{
            "url": "https://example.com/file.pdf",
            "destination_path": "uploads/file.pdf",
            "storage": {
                "type": "memory"
            }
        }"#;

        let request: DownloadRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.timeout_secs, 300); // default timeout
        assert_eq!(request.content_type, None);
    }

    #[test]
    fn test_generate_storage_url_s3() {
        let config = StorageConfig::S3 {
            bucket: "test-bucket".to_string(),
            region: "us-east-1".to_string(),
            access_key_id: "key".to_string(),
            secret_access_key: "secret".to_string(),
            endpoint: None,
        };

        let url = generate_storage_url(&config, "path/to/file.pdf");
        assert_eq!(
            url,
            Some("https://test-bucket.s3.us-east-1.amazonaws.com/path/to/file.pdf".to_string())
        );
    }

    #[test]
    fn test_generate_storage_url_s3_with_endpoint() {
        let config = StorageConfig::S3 {
            bucket: "test-bucket".to_string(),
            region: "auto".to_string(),
            access_key_id: "key".to_string(),
            secret_access_key: "secret".to_string(),
            endpoint: Some("https://account.r2.cloudflarestorage.com".to_string()),
        };

        let url = generate_storage_url(&config, "path/to/file.pdf");
        assert_eq!(
            url,
            Some(
                "https://account.r2.cloudflarestorage.com/test-bucket/path/to/file.pdf".to_string()
            )
        );
    }

    #[test]
    fn test_generate_storage_url_azure() {
        let config = StorageConfig::Azure {
            container: "test-container".to_string(),
            account_name: "testaccount".to_string(),
            account_key: "key".to_string(),
        };

        let url = generate_storage_url(&config, "path/to/file.pdf");
        assert_eq!(
            url,
            Some(
                "https://testaccount.blob.core.windows.net/test-container/path/to/file.pdf"
                    .to_string()
            )
        );
    }

    #[test]
    fn test_generate_storage_url_gcs() {
        let config = StorageConfig::Gcs {
            bucket: "test-bucket".to_string(),
            credential: "cred".to_string(),
        };

        let url = generate_storage_url(&config, "path/to/file.pdf");
        assert_eq!(
            url,
            Some("https://storage.googleapis.com/test-bucket/path/to/file.pdf".to_string())
        );
    }

    #[test]
    fn test_generate_storage_url_memory() {
        let config = StorageConfig::Memory {};
        let url = generate_storage_url(&config, "path/to/file.pdf");
        assert_eq!(url, None);
    }

    #[tokio::test]
    async fn test_create_operator_memory() {
        let config = StorageConfig::Memory {};
        let result = create_operator(&config);
        assert!(result.is_ok());
    }

    // Integration tests (require real credentials)
    #[cfg(feature = "integration-tests")]
    mod integration {
        use super::*;

        #[tokio::test]
        async fn test_download_file_success() {
            // Use httpbin for testing
            let url = "https://httpbin.org/bytes/1024";
            let result = download_file(url, 30).await;
            assert!(result.is_ok());
            let bytes = result.unwrap();
            assert_eq!(bytes.len(), 1024);
        }

        #[tokio::test]
        async fn test_download_file_not_found() {
            let url = "https://httpbin.org/status/404";
            let result = download_file(url, 30).await;
            assert!(result.is_err());
        }

        #[tokio::test]
        async fn test_upload_to_memory_storage() {
            let config = StorageConfig::Memory {};
            let operator = create_operator(&config).unwrap();

            let data = bytes::Bytes::from("test data");
            let result = upload_file(&operator, "test.txt", data.clone(), Some("text/plain")).await;
            assert!(result.is_ok());

            // Verify the file was uploaded
            let read_result = operator.read("test.txt").await;
            assert!(read_result.is_ok());
            assert_eq!(read_result.unwrap(), data);
        }
    }
}
