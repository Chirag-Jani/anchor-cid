# anchor-cid

A simple utility crate to upload files to IPFS and anchor resulting CIDs on Solana.

## Purpose

This crate provides a clean, reusable library for:
- Uploading files to IPFS using Pinata REST API (v1)
- *(Future)* Anchoring the resulting IPFS CIDs as transactions on Solana
- *(Future)* Support for additional IPFS providers (Infura, Web3Storage)

## Current Status

**v0.1.0 - Pinata Upload Only**

Currently supports:
- ✅ Pinata IPFS file uploads
- ✅ Configuration management (API key/secret)
- ✅ Clean error handling
- ✅ Async/await support

**Coming Soon:**
- 🔄 Solana CID anchoring
- 🔄 Additional IPFS providers (Infura, Web3Storage)
- 🔄 Retry logic with exponential backoff
- 🔄 Environment variable configuration

## Components

### 1. Config Module
- ✅ Pinata API key and secret management
- ✅ Builder pattern for configuration
- 🔄 Environment variable loading (planned)

### 2. IPFS Client (Pinata)
- ✅ `upload_file(path) -> CID`
- ✅ REST API integration
- ✅ Proper error handling
- 🔄 Retry logic (planned)

### 3. Solana Client Helper *(Future)*
- `anchor_cid(cid) -> TxID`
- Create Solana transactions to anchor IPFS CIDs
- Handle transaction signing and submission

### 4. High-Level API *(Future)*
- `upload_and_anchor(path) -> (CID, TxID)`
- Convenient single-function interface for the complete workflow
- Combines IPFS upload and Solana anchoring

## Requirements

- ✅ Use Pinata REST API for IPFS operations
- ✅ Proper error handling throughout
- ✅ Full async/await support
- ✅ Clean, reusable, well-structured library code
- ✅ Comprehensive error types and results
- 🔄 Retry logic for network operations (planned)
- 🔄 Solana blockchain integration (planned)
- 🔄 Multiple IPFS provider support (planned)

## Outputs

- **CID**: Content Identifier from IPFS after file upload ✅
- **TxID**: Solana transaction signature for anchoring the CID *(Future)*

## Scope

This is a **utility crate only** — it does not include:
- Solana program code
- Validation scripts
- Example applications
- Integration tests (beyond unit tests)

## Task List

### Phase 1: Project Setup ✅
- [x] Initialize Rust crate structure
- [x] Set up Cargo.toml with dependencies
- [x] Define error types and result wrappers
- [x] Create module structure (config, ipfs)

### Phase 2: Configuration Module ✅
- [x] Design config struct for API keys
- [x] Implement config builder pattern
- [x] Add validation for required config fields
- [ ] Implement environment variable loading

### Phase 3: IPFS Client - Pinata (Current)
- [x] Create Pinata client structure
- [ ] Implement Pinata REST API file upload
- [ ] Add retry logic with exponential backoff
- [ ] Add proper error handling for Pinata API responses
- [ ] Handle file reading and multipart form data

### Phase 4: IPFS Client - Additional Providers *(Future)*
- [ ] Create IPFS client trait/interface
- [ ] Implement Infura REST API client
- [ ] Implement Web3Storage REST API client
- [ ] Add provider selection to config

### Phase 5: Solana Client *(Future)*
- [ ] Set up Solana SDK dependencies
- [ ] Create Solana client wrapper
- [ ] Implement transaction building for CID anchoring
- [ ] Add transaction signing logic
- [ ] Implement `anchor_cid(cid) -> TxID` function
- [ ] Add transaction confirmation/status checking

### Phase 6: High-Level API *(Future)*
- [ ] Implement `upload_and_anchor(path) -> (CID, TxID)` function
- [ ] Add comprehensive error handling
- [ ] Ensure proper async/await usage throughout
- [ ] Add documentation and examples

### Phase 7: Polish
- [ ] Add comprehensive documentation
- [ ] Write unit tests for each module
- [ ] Add integration tests where applicable
- [ ] Review and refactor for code quality
- [ ] Ensure all error paths are handled

## Dependencies

**Current:**
- `reqwest` - HTTP client for REST API calls (with json, multipart features)
- `tokio` - Async runtime
- `serde` - Serialization/deserialization
- `serde_json` - JSON handling
- `thiserror` - Error handling

**Future:**
- `solana-sdk` / `solana-client` - Solana blockchain integration
- `dotenv` - Environment variable management (optional)

## Usage

### Current (Pinata Upload Only)

```rust
use anchor_cid::{upload_file, Config};

#[tokio::main]
async fn main() -> Result<(), anchor_cid::Error> {
    let config = Config::builder()
        .api_key("your-pinata-api-key".to_string())
        .api_secret("your-pinata-api-secret".to_string())
        .build()?;
    
    let cid = upload_file(&config, "./my-file.txt").await?;
    println!("Uploaded to IPFS: {}", cid);
    Ok(())
}
```

### Future (With Solana Anchoring)

```rust
use anchor_cid::{upload_and_anchor, Config};

#[tokio::main]
async fn main() -> Result<(), anchor_cid::Error> {
    let config = Config::from_env()?;
    let (cid, tx_id) = upload_and_anchor(&config, "./my-file.txt").await?;
    println!("Uploaded to IPFS: {}", cid);
    println!("Anchored on Solana: {}", tx_id);
    Ok(())
}
```

## Project Structure

```
src/
├── lib.rs      # Public API
├── config.rs   # Configuration management
├── ipfs.rs     # Pinata IPFS client
└── error.rs    # Error types
```

## Roadmap

1. **v0.1.0** (Current) - Pinata IPFS uploads
2. **v0.2.0** - Add retry logic and better error handling
3. **v0.3.0** - Add Solana CID anchoring
4. **v0.4.0** - Add Infura IPFS provider support
5. **v0.5.0** - Add Web3Storage IPFS provider support
6. **v1.0.0** - Stable API with all features
