pub mod config;
pub mod error;
pub mod ipfs;

pub use config::Config;
pub use error::{Error, Result};

/// Upload a file to IPFS via Pinata and return its CID
pub async fn upload_file(config: &Config, path: &str) -> Result<String> {
    ipfs::upload_file(config, path).await
}
