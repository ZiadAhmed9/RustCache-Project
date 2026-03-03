use std::hash::Hash;
use std::time::Duration;

use crate::cache::Cache;
use crate::error::{CacheError, CacheResult};
use crate::policy::EvictionPolicy;

/// Builder for constructing a [Cache] with custom configuration.
///
/// # Examples
///
/// ```
/// use rustcache::builder::CacheBuilder;
/// use rustcache::policy::lru::LruPolicy;
/// use std::time::Duration;
///
/// let cache = CacheBuilder::new()
///     .capacity(1000)
///     .default_ttl(Duration::from_secs(300))
///     .build::<String, String, LruPolicy<String>>(LruPolicy::new())
///     .unwrap();
/// ```
pub struct CacheBuilder {
    capacity: usize,
    default_ttl: Option<Duration>,
}

impl CacheBuilder {
    /// Creates a new builder with default settings (capacity: 1024).
    pub fn new() -> Self {
        Self {
            capacity: 1024,
            default_ttl: None,
        }
    }

    /// Sets the maximum number of entries the cache can hold.
    pub fn capacity(mut self, capacity: usize) -> Self {
        self.capacity = capacity;
        self
    }

    /// Sets the default TTL applied to entries without an explicit TTL.
    pub fn default_ttl(mut self, ttl: Duration) -> Self {
        self.default_ttl = Some(ttl);
        self
    }

    /// Builds the cache with the specified eviction policy.
    pub fn build<K, V, P>(self, policy: P) -> CacheResult<Cache<K, V, P>>
    where
        K: Hash + Eq + Clone + Send + Sync,
        V: Clone + Send + Sync,
        P: EvictionPolicy<K>,
    {
        if self.capacity == 0 {
            return Err(CacheError::InvalidConfig(
                "capacity must be greater than 0".to_string(),
            ));
        }

        let cache = match self.default_ttl {
            Some(ttl) => Cache::with_default_ttl(self.capacity, policy, ttl),
            None => Cache::new(self.capacity, policy),
        };

        Ok(cache)
    }
}

impl Default for CacheBuilder {
    fn default() -> Self {
        Self::new()
    }
}