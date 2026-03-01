//! # RustCache
//!
//! A high-performance, thread-safe, in-memory caching library for Rust.
//!
//! ## Features
//!
//! - **Generic**: Cache any `Clone` type with any `Hash + Eq` key
//! - **TTL Expiration**: Automatic time-based entry expiration
//! - **Eviction Policies**: Pluggable LRU and LFU eviction strategies
//! - **Thread-Safe**: Safe concurrent access via `Arc` and `RwLock`
//! - **Async Support**: Tokio-based async API with background cleanup
//! - **Builder Pattern**: Ergonomic cache configuration
//! - **Statistics**: Track hits, misses, evictions, and more
//!
//! ## Quick Start
//!
//! `
//! use rustcache::builder::CacheBuilder;
//! use rustcache::policy::lru::LruPolicy;
//! use std::time::Duration;
//!
//! let cache = CacheBuilder::new()
//!     .capacity(1000)
//!     .default_ttl(Duration::from_secs(300))
//!     .build(LruPolicy::new())
//!     .unwrap();
//!
//! cache.insert(""user:1"".to_string(), ""Alice"".to_string(), None).unwrap();
//! let name = cache.get(&""user:1"".to_string()).unwrap();
//! assert_eq!(name, ""Alice"");
//! `

pub mod async_cache;
pub mod builder;
pub mod cache;
pub mod entry;
pub mod error;
pub mod policy;
pub mod stats;

/// Re-export commonly used types.
pub mod prelude {
    pub use crate::builder::CacheBuilder;
    pub use crate::cache::Cache;
    pub use crate::error::{CacheError, CacheResult};
    pub use crate::policy::lru::LruPolicy;
    pub use crate::policy::lfu::LfuPolicy;
    pub use crate::policy::EvictionPolicy;
    pub use crate::stats::CacheStats;
}