use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use crate::entry::CacheEntry;
use crate::error::{CacheError, CacheResult};
use crate::policy::EvictionPolicy;
use crate::stats::CacheStats;

/// A thread-safe, in-memory cache with TTL, eviction, and statistics tracking.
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
    stats: Arc<CacheStats>,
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
            stats: Arc::new(CacheStats::new()),
        }
    }

    /// Creates a new cache with a default TTL for all entries.
    pub fn with_default_ttl(capacity: usize, policy: P, ttl: Duration) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            policy: Arc::new(RwLock::new(policy)),
            capacity,
            default_ttl: Some(ttl),
            stats: Arc::new(CacheStats::new()),
        }
    }

    /// Inserts a key-value pair into the cache with an optional TTL.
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
                    self.stats.record_eviction();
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
        self.stats.record_insertion();

        Ok(old)
    }

    /// Retrieves a clone of the value associated with the key.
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
                self.stats.record_expiration();
                self.stats.record_miss();
                return Err(CacheError::EntryExpired);
            }

            entry.touch();
            let mut policy = self
                .policy
                .write()
                .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
            policy.on_access(key);
            self.stats.record_hit();
            Ok(entry.value().clone())
        } else {
            self.stats.record_miss();
            Err(CacheError::KeyNotFound)
        }
    }

    /// Removes a key from the cache.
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

    pub fn len(&self) -> CacheResult<usize> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store.len())
    }

    pub fn is_empty(&self) -> CacheResult<bool> {
        Ok(self.len()? == 0)
    }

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
        self.stats.reset();
        Ok(())
    }

    pub fn contains_key(&self, key: &K) -> CacheResult<bool> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store.contains_key(key))
    }

    /// Returns a reference to the cache statistics.
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns all keys currently in the cache.
    pub fn keys(&self) -> CacheResult<Vec<K>> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store.keys().cloned().collect())
    }

    /// Removes all expired entries from the cache.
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
            self.stats.record_expiration();
        }

        Ok(count)
    }

    /// Returns all non-expired key-value pairs.
    pub fn entries(&self) -> CacheResult<Vec<(K, V)>> {
        let store = self
            .store
            .read()
            .map_err(|e| CacheError::LockPoisoned(e.to_string()))?;
        Ok(store
            .iter()
            .filter(|(_, entry)| !entry.is_expired())
            .map(|(k, entry)| (k.clone(), entry.value().clone()))
            .collect())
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
            stats: Arc::clone(&self.stats),
        }
    }
}