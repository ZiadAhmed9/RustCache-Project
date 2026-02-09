use rustcache::cache::Cache;
use rustcache::error::CacheError;
use rustcache::policy::lru::LruPolicy;
use std::thread;
use std::time::Duration;

#[test]
fn test_insert_and_get() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache.insert("key1".to_string(), 42, None).unwrap();
    assert_eq!(cache.get(&"key1".to_string()).unwrap(), 42);
}

#[test]
fn test_insert_overwrite() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache.insert("key1".to_string(), 42, None).unwrap();
    let old = cache.insert("key1".to_string(), 100, None).unwrap();
    assert_eq!(old, Some(42));
    assert_eq!(cache.get(&"key1".to_string()).unwrap(), 100);
}

#[test]
fn test_key_not_found() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    let result = cache.get(&"nonexistent".to_string());
    assert!(matches!(result, Err(CacheError::KeyNotFound)));
}

#[test]
fn test_remove() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache.insert("key1".to_string(), 42, None).unwrap();
    let removed = cache.remove(&"key1".to_string()).unwrap();
    assert_eq!(removed, Some(42));
    assert!(cache.get(&"key1".to_string()).is_err());
}

#[test]
fn test_ttl_expiration() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache
        .insert("key1".to_string(), 42, Some(Duration::from_millis(50)))
        .unwrap();
    assert_eq!(cache.get(&"key1".to_string()).unwrap(), 42);
    thread::sleep(Duration::from_millis(100));
    assert!(matches!(
        cache.get(&"key1".to_string()),
        Err(CacheError::EntryExpired)
    ));
}

#[test]
fn test_capacity_eviction() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(3, LruPolicy::new());
    cache.insert("a".to_string(), 1, None).unwrap();
    cache.insert("b".to_string(), 2, None).unwrap();
    cache.insert("c".to_string(), 3, None).unwrap();
    cache.insert("d".to_string(), 4, None).unwrap();

    assert!(cache.get(&"a".to_string()).is_err());
    assert_eq!(cache.get(&"b".to_string()).unwrap(), 2);
}

#[test]
fn test_clear() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache.insert("key1".to_string(), 1, None).unwrap();
    cache.insert("key2".to_string(), 2, None).unwrap();
    cache.clear().unwrap();
    assert!(cache.is_empty().unwrap());
}

#[test]
fn test_contains_key() {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());
    cache.insert("key1".to_string(), 42, None).unwrap();
    assert!(cache.contains_key(&"key1".to_string()).unwrap());
    assert!(!cache.contains_key(&"key2".to_string()).unwrap());
}