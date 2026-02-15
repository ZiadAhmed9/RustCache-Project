use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::RwLock;
use tokio::time;

use crate::entry::CacheEntry;
use crate::error::{CacheError, CacheResult};
use crate::policy::EvictionPolicy;

/// An async-ready, in-memory cache backed by `tokio::sync::RwLock`.
///
/// Supports background cleanup of expired entries via a spawned tokio task.
pub struct AsyncCache<K, V, P>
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

impl<K, V, P> AsyncCache<K, V, P>
where
    K: Hash + Eq + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
    P: EvictionPolicy<K> + 'static,
{
    /// Creates a new async cache.
    pub fn new(capacity: usize, policy: P) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            policy: Arc::new(RwLock::new(policy)),
            capacity,
            default_ttl: None,
        }
    }

    /// Creates a new async cache with a default TTL.
    pub fn with_default_ttl(capacity: usize, policy: P, ttl: Duration) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::with_capacity(capacity))),
            policy: Arc::new(RwLock::new(policy)),
            capacity,
            default_ttl: Some(ttl),
        }
    }

    /// Inserts a key-value pair into the cache.
    pub async fn insert(&self, key: K, value: V, ttl: Option<Duration>) -> CacheResult<Option<V>> {
        let effective_ttl = ttl.or(self.default_ttl);
        let entry = CacheEntry::new(value, effective_ttl);

        let mut store = self.store.write().await;
        let old = if let Some(old_entry) = store.remove(&key) {
            Some(old_entry.into_value())
        } else {
            if store.len() >= self.capacity {
                let mut policy = self.policy.write().await;
                if let Some(evicted_key) = policy.evict() {
                    store.remove(&evicted_key);
                }
            }
            None
        };

        store.insert(key.clone(), entry);
        let mut policy = self.policy.write().await;
        policy.on_insert(key);
        Ok(old)
    }

    /// Retrieves a value from the cache.
    pub async fn get(&self, key: &K) -> CacheResult<V> {
        let mut store = self.store.write().await;

        if let Some(entry) = store.get_mut(key) {
            if entry.is_expired() {
                store.remove(key);
                let mut policy = self.policy.write().await;
                policy.on_remove(key);
                return Err(CacheError::EntryExpired);
            }
            entry.touch();
            let mut policy = self.policy.write().await;
            policy.on_access(key);
            Ok(entry.value().clone())
        } else {
            Err(CacheError::KeyNotFound)
        }
    }

    /// Removes a key from the cache.
    pub async fn remove(&self, key: &K) -> CacheResult<Option<V>> {
        let mut store = self.store.write().await;
        let removed = store.remove(key).map(|e| e.into_value());
        if removed.is_some() {
            let mut policy = self.policy.write().await;
            policy.on_remove(key);
        }
        Ok(removed)
    }

    /// Returns the number of entries in the cache.
    pub async fn len(&self) -> usize {
        self.store.read().await.len()
    }

    /// Returns true if the cache is empty.
    pub async fn is_empty(&self) -> bool {
        self.store.read().await.is_empty()
    }

    /// Clears all entries from the cache.
    pub async fn clear(&self) {
        let mut store = self.store.write().await;
        store.clear();
        let mut policy = self.policy.write().await;
        policy.clear();
    }

    /// Spawns a background task that periodically cleans up expired entries.
    ///
    /// Returns a `JoinHandle` that can be used to abort the cleanup task.
    pub fn spawn_cleanup_task(&self, interval: Duration) -> tokio::task::JoinHandle<()> {
        let store = Arc::clone(&self.store);
        let policy = Arc::clone(&self.policy);

        tokio::spawn(async move {
            let mut ticker = time::interval(interval);
            loop {
                ticker.tick().await;
                let mut store = store.write().await;
                let expired_keys: Vec<K> = store
                    .iter()
                    .filter(|(_, entry)| entry.is_expired())
                    .map(|(k, _)| k.clone())
                    .collect();

                if !expired_keys.is_empty() {
                    let mut policy = policy.write().await;
                    for key in &expired_keys {
                        store.remove(key);
                        policy.on_remove(key);
                    }
                }
            }
        })
    }
}

impl<K, V, P> Clone for AsyncCache<K, V, P>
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