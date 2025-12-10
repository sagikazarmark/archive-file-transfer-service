#[cfg(test)]
mod tests {
    use crate::{
        create_operator, parse_storage_url, DownloadRequest, StorageDestination, StorageType,
    };
    use serde_json;

    #[test]
    fn test_parse_storage_url_s3() {
        let url = "s3://test-bucket/path/to/file.txt";
        let result = parse_storage_url(url).unwrap();

        assert_eq!(result.bucket_or_container, "test-bucket");
        assert_eq!(result.path, "path/to/file.txt");
        assert!(matches!(result.storage_type, StorageType::S3));
        assert_eq!(result.endpoint, None);
    }

    #[test]
    fn test_parse_storage_url_azure() {
        let url = "azure://test-container/path/to/file.txt";
        let result = parse_storage_url(url).unwrap();

        assert_eq!(result.bucket_or_container, "test-container");
        assert_eq!(result.path, "path/to/file.txt");
        assert!(matches!(result.storage_type, StorageType::Azure));
    }

    #[test]
    fn test_transfer_request_deserialization() {
        let json = r#"{
            "url": "https://example.com/file.pdf",
            "destination_url": "s3://my-bucket/uploads/file.pdf",
            "timeout_secs": 300,
            "content_type": "application/pdf"
        }"#;

        let request: DownloadRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.url, "https://example.com/file.pdf");
        assert_eq!(request.destination_url, "s3://my-bucket/uploads/file.pdf");
        assert_eq!(request.timeout_secs, 300);
        assert_eq!(request.content_type, Some("application/pdf".to_string()));
    }

    #[test]
    fn test_transfer_request_with_defaults() {
        let json = r#"{
            "url": "https://example.com/file.pdf",
            "destination_url": "memory://uploads/file.pdf"
        }"#;

        let request: DownloadRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.timeout_secs, 0); // default timeout
        assert_eq!(request.content_type, None);
    }

    #[test]
    fn test_parse_storage_url_with_endpoint() {
        let url = "s3://test-bucket/path/to/file.pdf?endpoint=https://custom.endpoint.com";
        let result = parse_storage_url(url).unwrap();

        assert_eq!(result.bucket_or_container, "test-bucket");
        assert_eq!(result.path, "path/to/file.pdf");
        assert!(matches!(result.storage_type, StorageType::S3));
        assert_eq!(
            result.endpoint,
            Some("https://custom.endpoint.com".to_string())
        );
    }

    #[test]
    fn test_parse_storage_url_gcs() {
        let url = "gcs://test-bucket/path/to/file.pdf";
        let result = parse_storage_url(url).unwrap();

        assert_eq!(result.bucket_or_container, "test-bucket");
        assert_eq!(result.path, "path/to/file.pdf");
        assert!(matches!(result.storage_type, StorageType::Gcs));
    }

    #[test]
    fn test_parse_storage_url_memory() {
        let url = "memory://test-path/file.txt";
        let result = parse_storage_url(url).unwrap();

        assert_eq!(result.bucket_or_container, "test-path");
        assert_eq!(result.path, "file.txt");
        assert!(matches!(result.storage_type, StorageType::Memory));
    }

    #[test]
    fn test_parse_storage_url_invalid_scheme() {
        let url = "invalid://test-bucket/path";
        let result = parse_storage_url(url);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_storage_url_missing_path() {
        let url = "s3://test-bucket/";
        let result = parse_storage_url(url);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_operator_memory() {
        let destination = StorageDestination {
            storage_type: StorageType::Memory,
            bucket_or_container: "test".to_string(),
            path: "test.txt".to_string(),
            endpoint: None,
        };
        let result = create_operator(&destination);
        assert!(result.is_ok());
    }

    // Integration tests (require real credentials)
    #[cfg(feature = "integration-tests")]
    mod integration {
        use super::*;

        #[tokio::test]
        async fn test_upload_to_memory_storage() {
            let destination = StorageDestination {
                storage_type: StorageType::Memory,
                bucket_or_container: "test".to_string(),
                path: "test.txt".to_string(),
                endpoint: None,
            };
            let operator = create_operator(&destination).unwrap();

            let data = bytes::Bytes::from("test data");
            let result = operator.write("test.txt", data.clone()).await;
            assert!(result.is_ok());

            // Verify the file was uploaded
            let read_result = operator.read("test.txt").await;
            assert!(read_result.is_ok());
            assert_eq!(read_result.unwrap().to_bytes(), data);
        }
    }
}
