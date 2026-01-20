use thiserror::Error;

/// Errors that can occur during cache operations.
#[derive(Debug, Error)]
pub enum CacheError {
    /// The requested key was not found in the cache.
    #[error("key not found in cache")]
    KeyNotFound,

    /// The cache has reached its maximum capacity.
    #[error("cache capacity exceeded (max: {max})")]
    CapacityExceeded { max: usize },

    /// The requested entry has expired.
    #[error("entry has expired")]
    EntryExpired,

    /// Invalid configuration was provided.
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),

    /// A lock was poisoned due to a thread panic.
    #[error("lock poisoned: {0}")]
    LockPoisoned(String),

    /// Serialization or deserialization failed.
    #[error("serialization error: {0}")]
    SerializationError(String),
}

/// A specialized Result type for cache operations.
pub type CacheResult<T> = Result<T, CacheError>;