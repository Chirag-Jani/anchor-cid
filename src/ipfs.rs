use crate::config::Config;
use crate::error::{Error, Result};

/// Pinata IPFS client
pub struct PinataClient {
    api_key: String,
    api_secret: String,
    client: reqwest::Client,
}

impl PinataClient {
    pub fn new(config: &Config) -> Result<Self> {
        Ok(Self {
            api_key: config.api_key.clone(),
            api_secret: config.api_secret.clone(),
            client: reqwest::Client::new(),
        })
    }

    /// Upload a file to IPFS via Pinata
    pub async fn upload_file(&self, _path: &str) -> Result<String> {
        // TODO: Implement Pinata file upload
        Err(Error::Ipfs("Pinata upload not yet implemented".to_string()))
    }
}

/// Upload a file to IPFS using Pinata
pub async fn upload_file(config: &Config, path: &str) -> Result<String> {
    let client = PinataClient::new(config)?;
    client.upload_file(path).await
}
