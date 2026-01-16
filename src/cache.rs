use std::collections::HashMap;
use std::hash::Hash;
use std::time::Duration;

use crate::entry::CacheEntry;

/// A basic in-memory cache with configurable capacity and TTL support.
pub struct Cache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    store: HashMap<K, CacheEntry<V>>,
    capacity: usize,
    default_ttl: Option<Duration>,
}

impl<K, V> Cache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    /// Creates a new cache with the given maximum capacity.
    pub fn new(capacity: usize) -> Self {
        Self {
            store: HashMap::with_capacity(capacity),
            capacity,
            default_ttl: None,
        }
    }

    /// Creates a new cache with a default TTL for all entries.
    pub fn with_default_ttl(capacity: usize, ttl: Duration) -> Self {
        Self {
            store: HashMap::with_capacity(capacity),
            capacity,
            default_ttl: Some(ttl),
        }
    }

    /// Inserts a key-value pair with an optional TTL override.
    pub fn insert(&mut self, key: K, value: V, ttl: Option<Duration>) -> Option<V> {
        let effective_ttl = ttl.or(self.default_ttl);
        let entry = CacheEntry::new(value, effective_ttl);
        self.store
            .insert(key, entry)
            .map(|old| old.into_value())
    }

    /// Retrieves a value, returning None if expired or missing.
    pub fn get(&mut self, key: &K) -> Option<V> {
        // Check expiration first
        if let Some(entry) = self.store.get(key) {
            if entry.is_expired() {
                self.store.remove(key);
                return None;
            }
        }

        if let Some(entry) = self.store.get_mut(key) {
            entry.touch();
            Some(entry.value().clone())
        } else {
            None
        }
    }

    /// Removes a key from the cache.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.store.remove(key).map(|e| e.into_value())
    }

    /// Returns the number of entries in the cache.
    pub fn len(&self) -> usize {
        self.store.len()
    }

    /// Returns true if the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// Returns the maximum capacity of the cache.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clears all entries from the cache.
    pub fn clear(&mut self) {
        self.store.clear();
    }

    /// Removes all expired entries, returning how many were removed.
    pub fn evict_expired(&mut self) -> usize {
        let expired_keys: Vec<K> = self
            .store
            .iter()
            .filter(|(_, entry)| entry.is_expired())
            .map(|(k, _)| k.clone())
            .collect();
        let count = expired_keys.len();
        for key in expired_keys {
            self.store.remove(&key);
        }
        count
    }
}