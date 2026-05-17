//! MinIO 存储实现

use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::region::Region;
use std::path::Path;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub struct MinioStorage {
    bucket: Bucket,
}

impl MinioStorage {
    pub fn new(
        endpoint: &str,
        access_key: &str,
        secret_key: &str,
        bucket_name: &str,
        region: &str,
    ) -> Result<Self, String> {
        let credentials = Credentials::new(
            Some(access_key),
            Some(secret_key),
            None,
            None,
            None,
        ).map_err(|e| format!("Failed to create credentials: {}", e))?;

        let region = Region::Custom {
            region: region.to_string(),
            endpoint: endpoint.to_string(),
        };

        let bucket = Bucket::new(bucket_name, region, credentials)
            .map_err(|e| format!("Failed to create bucket: {}", e))?
            .with_path_style();

        Ok(Self { bucket })
    }

    pub async fn upload(&self, key: &str, data: &[u8], content_type: &str) -> Result<(), String> {
        self.bucket
            .put_object_with_content_type(key, data, content_type)
            .await
            .map_err(|e| format!("Upload failed: {}", e))?;

        Ok(())
    }

    pub async fn upload_file(&self, key: &str, file_path: &Path, content_type: &str) -> Result<(), String> {
        let mut file = fs::File::open(file_path)
            .await
            .map_err(|e| format!("Failed to open file: {}", e))?;

        self.bucket
            .put_object_stream_with_content_type(&mut file, key, content_type)
            .await
            .map_err(|e| format!("Upload stream failed: {}", e))?;

        Ok(())
    }

    pub async fn download(&self, key: &str) -> Result<Vec<u8>, String> {
        let response = self.bucket
            .get_object(key)
            .await
            .map_err(|e| format!("Download failed: {}", e))?;

        Ok(response.bytes().to_vec())
    }

    pub async fn download_to_file(&self, key: &str, file_path: &Path) -> Result<(), String> {
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        let mut file = fs::File::create(file_path)
            .await
            .map_err(|e| format!("Failed to create file: {}", e))?;

        self.bucket
            .get_object_stream(key, &mut file)
            .await
            .map_err(|e| format!("Download stream failed: {}", e))?;

        Ok(())
    }

    pub async fn presigned_url(&self, key: &str, expiry_secs: u32) -> Result<String, String> {
        let url = self.bucket
            .presign_get(key, expiry_secs, None)
            .await
            .map_err(|e| format!("Failed to generate presigned URL: {}", e))?;

        Ok(url)
    }

    pub async fn delete(&self, key: &str) -> Result<(), String> {
        self.bucket
            .delete_object(key)
            .await
            .map_err(|e| format!("Delete failed: {}", e))?;

        Ok(())
    }

    pub async fn exists(&self, key: &str) -> Result<bool, String> {
        let result = self.bucket
            .head_object(key)
            .await
            .map_err(|e| format!("Head object failed: {}", e))?;

        Ok(result.status_code() == 200)
    }

    pub async fn list_objects(&self, prefix: &str) -> Result<Vec<String>, String> {
        let result = self.bucket
            .list(prefix.to_string(), Some("/".to_string()))
            .await
            .map_err(|e| format!("List objects failed: {}", e))?;

        let keys: Vec<String> = result
            .into_iter()
            .flat_map(|list| list.contents.into_iter().map(|obj| obj.key))
            .collect();

        Ok(keys)
    }

    pub fn bucket_name(&self) -> &str {
        self.bucket.name()
    }
}
