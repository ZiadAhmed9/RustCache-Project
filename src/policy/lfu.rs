use std::collections::HashMap;
use std::hash::Hash;

use super::EvictionPolicy;

/// Least Frequently Used eviction policy.
///
/// Tracks access frequency and evicts the entry that has been
/// accessed the fewest times when the cache reaches capacity.
#[derive(Debug)]
pub struct LfuPolicy<K> {
    frequencies: HashMap<K, u64>,
    min_freq: u64,
}

impl<K: Hash + Eq + Clone> LfuPolicy<K> {
    /// Creates a new empty LFU policy.
    pub fn new() -> Self {
        Self {
            frequencies: HashMap::new(),
            min_freq: 0,
        }
    }

    fn update_min_freq(&mut self) {
        self.min_freq = self
            .frequencies
            .values()
            .copied()
            .min()
            .unwrap_or(0);
    }
}

impl<K: Hash + Eq + Clone> Default for LfuPolicy<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq + Clone + Send + Sync> EvictionPolicy<K> for LfuPolicy<K> {
    fn on_access(&mut self, key: &K) {
        if let Some(freq) = self.frequencies.get_mut(key) {
            *freq += 1;
            if *freq - 1 == self.min_freq {
                self.update_min_freq();
            }
        }
    }

    fn on_insert(&mut self, key: K) {
        self.frequencies.insert(key, 1);
        self.min_freq = 1;
    }

    fn on_remove(&mut self, key: &K) {
        self.frequencies.remove(key);
        self.update_min_freq();
    }

    fn evict(&mut self) -> Option<K> {
        let key = self
            .frequencies
            .iter()
            .min_by_key(|(_, &freq)| freq)
            .map(|(k, _)| k.clone())?;
        self.frequencies.remove(&key);
        self.update_min_freq();
        Some(key)
    }

    fn clear(&mut self) {
        self.frequencies.clear();
        self.min_freq = 0;
    }

    fn len(&self) -> usize {
        self.frequencies.len()
    }
}