use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::entry::CacheEntry;
use crate::error::{CacheError, CacheResult};
use crate::policy::EvictionPolicy;

/// A thread-safe, in-memory cache with TTL expiration and configurable eviction.
///
/// The cache uses `Arc<RwLock<...>>` internally, so cloning a `Cache`
/// creates a new handle to the same underlying data.
pub struct Cache<K, V, P>
where
    K: Hash + Eq + Clone + Send + Sync,
    V: Clone + Send + Sync,
    P: EvictionPolicy<K>,
{
    store: Arc<RwLock<HashMap<K, CacheEntry<V>>>>,
    policy: Arc<RwLock<P>>,
    capacity: usize,
    default_ttl: Option<Duration>,
}

impl<K, V, P> Cache<K, V, P>
where
    K: Hash + Eq + Clone + Send + Sync,
    V: Clone + Send + Sync,
    P: EvictionPolicy<K>,
{
    /// Creates a new cache with the given capacity and eviction policy.
    pub fn new(capacity: usize, policy: P) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            policy: Arc::new(RwLock::new(policy)),
            capacity,
            default_ttl: None,
        }
    }

    /// Creates a new cache with a default TTL for all entries.
    pub fn with_default_ttl(capacity: usize, policy: P, ttl: Duration) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            policy: Arc::new(RwLock::new(policy)),
            capacity,
            default_ttl: Some(ttl),
        }
    }

    /// Inserts a key-value pair into the cache with an optional TTL.
    ///
    /// If the cache is at capacity, the eviction policy determines which
    /// entry to remove. Returns the previous value if the key already existed.
    pub fn insert(&self, key: K, value: V, ttl: Option<Duration>) -> CacheResult<Option<V>> {
        let effective_ttl = ttl.or(self.default_ttl);
        let entry = CacheEntry::new(value, effective_ttl);

        let mut store = self
            .store
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;

        let old = if let Some(old_entry) = store.remove(&key) {
            Some(old_entry.into_value())
        } else {
            if store.len() >= self.capacity {
                let mut policy = self
                    .policy
                    .write()
                    .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
                if let Some(evicted_key) = policy.evict() {
                    store.remove(&evicted_key);
                }
            }
            None
        };

        store.insert(key.clone(), entry);
        let mut policy = self
            .policy
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        policy.on_insert(key);

        Ok(old)
    }

    /// Retrieves a clone of the value associated with the key.
    ///
    /// Returns an error if the key is not found or the entry has expired.
    /// Expired entries are automatically removed on access.
    pub fn get(&self, key: &K) -> CacheResult<V> {
        let mut store = self
            .store
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;

        if let Some(entry) = store.get_mut(key) {
            if entry.is_expired() {
                store.remove(key);
                let mut policy = self
                    .policy
                    .write()
                    .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
                policy.on_remove(key);
                return Err(CacheError::EntryExpired);
            }

            entry.touch();
            let mut policy = self
                .policy
                .write()
                .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
            policy.on_access(key);
            Ok(entry.value().clone())
        } else {
            Err(CacheError::KeyNotFound)
        }
    }

    /// Removes a key from the cache, returning the value if it existed.
    pub fn remove(&self, key: &K) -> CacheResult<Option<V>> {
        let mut store = self
            .store
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;

        let removed = store.remove(key).map(|entry| entry.into_value());
        if removed.is_some() {
            let mut policy = self
                .policy
                .write()
                .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
            policy.on_remove(key);
        }

        Ok(removed)
    }

    /// Returns the number of entries currently in the cache.
    pub fn len(&self) -> CacheResult<usize> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store.len())
    }

    /// Returns true if the cache contains no entries.
    pub fn is_empty(&self) -> CacheResult<bool> {
        Ok(self.len()? == 0)
    }

    /// Clears all entries from the cache.
    pub fn clear(&self) -> CacheResult<()> {
        let mut store = self
            .store
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        store.clear();
        let mut policy = self
            .policy
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        policy.clear();
        Ok(())
    }

    /// Returns true if the cache contains the given key.
    pub fn contains_key(&self, key: &K) -> CacheResult<bool> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store.contains_key(key))
    }

    /// Returns the maximum capacity of the cache.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Removes all expired entries from the cache.
    /// Returns the number of entries removed.
    pub fn evict_expired(&self) -> CacheResult<usize> {
        let mut store = self
            .store
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;

        let expired_keys: Vec<K> = store
            .iter()
            .filter(|(_, entry)| entry.is_expired())
            .map(|(k, _)| k.clone())
            .collect();

        let count = expired_keys.len();
        let mut policy = self
            .policy
            .write()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;

        for key in &expired_keys {
            store.remove(key);
            policy.on_remove(key);
        }

        Ok(count)
    }
}

impl<K, V, P> Clone for Cache<K, V, P>
where
    K: Hash + Eq + Clone + Send + Sync,
    V: Clone + Send + Sync,
    P: EvictionPolicy<K>,
{
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            policy: Arc::clone(&self.policy),
            capacity: self.capacity,
            default_ttl: self.default_ttl,
        }
    }
}