use crate::error::{Error, Result};

/// Configuration for Pinata IPFS uploads
#[derive(Debug, Clone)]
pub struct Config {
    /// Pinata API key
    pub api_key: String,
    /// Pinata API secret
    pub api_secret: String,
}

impl Config {
    /// Create a new config from environment variables
    pub fn from_env() -> Result<Self> {
        // TODO: Implement environment variable loading
        Err(Error::Config("Not yet implemented".to_string()))
    }

    /// Create a new config with a builder pattern
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }
}

/// Builder for Config
#[derive(Default)]
pub struct ConfigBuilder {
    api_key: Option<String>,
    api_secret: Option<String>,
}

impl ConfigBuilder {
    pub fn api_key(mut self, api_key: String) -> Self {
        self.api_key = Some(api_key);
        self
    }

    pub fn api_secret(mut self, api_secret: String) -> Self {
        self.api_secret = Some(api_secret);
        self
    }

    pub fn build(self) -> Result<Config> {
        let api_key = self
            .api_key
            .ok_or_else(|| Error::Config("Pinata API key is required".to_string()))?;

        let api_secret = self
            .api_secret
            .ok_or_else(|| Error::Config("Pinata API secret is required".to_string()))?;

        Ok(Config {
            api_key,
            api_secret,
        })
    }
}
