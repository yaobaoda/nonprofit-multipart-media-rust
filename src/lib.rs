use std::env;

pub const BASE_URL: &str = "https://api.infrai.cc";
pub const CAPABILITY: &str = "storage.multipart.create";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaUpload {
    pub donor_receipt_id: String,
    pub object_key: String,
    pub content_type: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadPlan {
    pub part_size: u64,
    pub part_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingApiKey,
    InvalidMedia(String),
    Api(String),
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingApiKey => write!(f, "INFRAI_API_KEY is required"),
            Self::InvalidMedia(message) => write!(f, "invalid media: {message}"),
            Self::Api(message) => write!(f, "storage request rejected: {message}"),
        }
    }
}

impl std::error::Error for ServiceError {}

pub fn plan_upload(media: &MediaUpload) -> Result<UploadPlan, ServiceError> {
    if media.bytes == 0 {
        return Err(ServiceError::InvalidMedia("media has no bytes".into()));
    }
    if media.object_key.is_empty() || media.content_type.is_empty() {
        return Err(ServiceError::InvalidMedia("key and content type are required".into()));
    }
    const PART_SIZE: u64 = 8 * 1024 * 1024;
    Ok(UploadPlan {
        part_size: PART_SIZE,
        part_count: media.bytes.div_ceil(PART_SIZE) as u32,
    })
}

pub trait StorageTransport {
    fn send(&self, method: &str, path: &str, body: &str, authorization: &str) -> Result<String, ServiceError>;
}

pub struct InfraiClient<T> {
    api_key: String,
    transport: T,
}

impl<T: StorageTransport> InfraiClient<T> {
    pub fn from_env(transport: T) -> Result<Self, ServiceError> {
        let api_key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
        Ok(Self { api_key, transport })
    }

    pub async fn create_bucket(&self, name: &str) -> Result<String, ServiceError> {
        self.request("POST", "/v1/storage/bucket/create", &format!("{{\"name\":\"{name}\"}}"))
    }

    pub async fn create_multipart(&self, bucket: &str, upload: &MediaUpload) -> Result<String, ServiceError> {
        let body = format!(
            "{{\"key\":\"{}\",\"content_type\":\"{}\",\"idempotency_key\":\"receipt:{}\"}}",
            upload.object_key, upload.content_type, upload.donor_receipt_id
        );
        self.request("POST", &format!("/v1/storage/multipart/create/{bucket}"), &body)
    }

    pub async fn presign_part(&self, upload_id: &str, part_number: u32) -> Result<String, ServiceError> {
        let body = format!("{{\"upload_id\":\"{upload_id}\",\"part_number\":{part_number},\"idempotency_key\":\"{upload_id}:{part_number}\"}}");
        self.request("POST", &format!("/v1/storage/multipart/presign_part/{upload_id}/{part_number}"), &body)
    }

    pub async fn complete(&self, upload_id: &str, parts: &str) -> Result<String, ServiceError> {
        let body = format!("{{\"parts\":{parts},\"idempotency_key\":\"complete:{upload_id}\"}}");
        self.request("POST", &format!("/v1/storage/multipart/complete/{upload_id}"), &body)
    }

    fn request(&self, method: &str, path: &str, body: &str) -> Result<String, ServiceError> {
        let authorization = format!("Bearer {}", self.api_key);
        let envelope = self.transport.send(method, path, body, &authorization)?;
        if envelope.contains("\"ok\":false") {
            return Err(ServiceError::Api(envelope));
        }
        Ok(envelope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_receipt_is_split_into_fixed_parts() {
        let media = MediaUpload {
            donor_receipt_id: "receipt-2026-04".into(),
            object_key: "receipts/receipt-2026-04.mp4".into(),
            content_type: "video/mp4".into(),
            bytes: 8 * 1024 * 1024 + 1,
        };
        assert_eq!(plan_upload(&media), Ok(UploadPlan { part_size: 8 * 1024 * 1024, part_count: 2 }));
    }
}
