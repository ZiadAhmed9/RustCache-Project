use std::collections::HashMap;
use std::hash::Hash;
use std::time::Duration;

use crate::entry::CacheEntry;

/// A basic in-memory cache with configurable capacity.
pub struct Cache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    store: HashMap<K, CacheEntry<V>>,
    capacity: usize,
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
        }
    }

    /// Inserts a key-value pair into the cache.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let entry = CacheEntry::new(value, None);
        self.store
            .insert(key, entry)
            .map(|old| old.into_value())
    }

    /// Retrieves a value from the cache.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        if let Some(entry) = self.store.get_mut(key) {
            entry.touch();
            Some(entry.value())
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
}