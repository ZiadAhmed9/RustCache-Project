use std::collections::HashMap;
use std::hash::Hash;

use super::EvictionPolicy;

/// Least Recently Used eviction policy.
///
/// Tracks access order and evicts the entry that was accessed
/// least recently when the cache is full.
#[derive(Debug)]
pub struct LruPolicy<K> {
    order: Vec<K>,
    positions: HashMap<K, usize>,
}

impl<K: Hash + Eq + Clone> LruPolicy<K> {
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            positions: HashMap::new(),
        }
    }
}

impl<K: Hash + Eq + Clone> Default for LruPolicy<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Hash + Eq + Clone + Send + Sync> EvictionPolicy<K> for LruPolicy<K> {
    fn on_access(&mut self, _key: &K) {
        // TODO: implement reordering
    }

    fn on_insert(&mut self, key: K) {
        let pos = self.order.len();
        self.positions.insert(key.clone(), pos);
        self.order.push(key);
    }

    fn on_remove(&mut self, key: &K) {
        if let Some(pos) = self.positions.remove(key) {
            self.order.remove(pos);
            for (i, k) in self.order.iter().enumerate().skip(pos) {
                self.positions.insert(k.clone(), i);
            }
        }
    }

    fn evict(&mut self) -> Option<K> {
        if self.order.is_empty() {
            None
        } else {
            let key = self.order.remove(0);
            self.positions.remove(&key);
            for (i, k) in self.order.iter().enumerate() {
                self.positions.insert(k.clone(), i);
            }
            Some(key)
        }
    }

    fn clear(&mut self) {
        self.order.clear();
        self.positions.clear();
    }

    fn len(&self) -> usize {
        self.order.len()
    }
}