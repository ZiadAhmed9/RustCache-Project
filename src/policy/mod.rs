pub mod lru;

use std::hash::Hash;

/// Trait for implementing cache eviction policies.
///
/// Eviction policies determine which entries to remove when the cache
/// reaches its capacity limit.
pub trait EvictionPolicy<K: Hash + Eq + Clone>: Send + Sync {
    /// Called when an existing key is accessed (cache hit).
    fn on_access(&mut self, key: &K);

    /// Called when a new key is inserted into the cache.
    fn on_insert(&mut self, key: K);

    /// Called when a key is removed from the cache.
    fn on_remove(&mut self, key: &K);

    /// Selects and returns the next key to evict.
    fn evict(&mut self) -> Option<K>;

    /// Clears all tracking data.
    fn clear(&mut self);

    /// Returns the number of tracked keys.
    fn len(&self) -> usize;

    /// Returns whether the policy is tracking any keys.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}