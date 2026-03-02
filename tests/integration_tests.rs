use rustcache::builder::CacheBuilder;
use rustcache::policy::lfu::LfuPolicy;
use rustcache::policy::lru::LruPolicy;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn test_builder_pattern() {
    let cache = CacheBuilder::new()
        .capacity(100)
        .default_ttl(Duration::from_secs(60))
        .build::<String, String, LruPolicy<String>>(LruPolicy::new())
        .unwrap();

    cache.insert("greeting".to_string(), "hello".to_string(), None).unwrap();
    assert_eq!(cache.get(&"greeting".to_string()).unwrap(), "hello");
}

#[test]
fn test_builder_zero_capacity() {
    let result = CacheBuilder::new()
        .capacity(0)
        .build::<String, String, LruPolicy<String>>(LruPolicy::new());
    assert!(result.is_err());
}

#[test]
fn test_concurrent_access() {
    let cache = Arc::new(
        CacheBuilder::new()
            .capacity(1000)
            .build::<String, i32, LruPolicy<String>>(LruPolicy::new())
            .unwrap(),
    );

    let mut handles = vec![];

    for i in 0..10 {
        let cache = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for j in 0..100 {
                let key = format!("thread-{}-key-{}", i, j);
                cache.insert(key, i * 100 + j, None).unwrap();
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    assert!(cache.len().unwrap() > 0);
}

#[test]
fn test_concurrent_read_write() {
    let cache = Arc::new(
        CacheBuilder::new()
            .capacity(100)
            .build::<String, i32, LruPolicy<String>>(LruPolicy::new())
            .unwrap(),
    );

    for i in 0..50 {
        cache.insert(format!("key-{}", i), i, None).unwrap();
    }

    let mut handles = vec![];

    for _ in 0..5 {
        let cache = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for i in 0..50 {
                let _ = cache.get(&format!("key-{}", i));
            }
        }));
    }

    for t in 0..5 {
        let cache = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for i in 0..10 {
                let key = format!("new-{}-{}", t, i);
                cache.insert(key, i, None).unwrap();
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_evict_expired() {
    let cache = CacheBuilder::new()
        .capacity(10)
        .build::<String, i32, LruPolicy<String>>(LruPolicy::new())
        .unwrap();

    cache
        .insert("expire1".to_string(), 1, Some(Duration::from_millis(50)))
        .unwrap();
    cache
        .insert("expire2".to_string(), 2, Some(Duration::from_millis(50)))
        .unwrap();
    cache
        .insert("keep".to_string(), 3, None)
        .unwrap();

    thread::sleep(Duration::from_millis(100));

    let evicted = cache.evict_expired().unwrap();
    assert_eq!(evicted, 2);
    assert_eq!(cache.len().unwrap(), 1);
    assert_eq!(cache.get(&"keep".to_string()).unwrap(), 3);
}

#[test]
fn test_hit_rate_statistics() {
    let cache = CacheBuilder::new()
        .capacity(10)
        .build::<String, i32, LruPolicy<String>>(LruPolicy::new())
        .unwrap();

    cache.insert("a".to_string(), 1, None).unwrap();
    for _ in 0..3 {
        let _ = cache.get(&"a".to_string());
    }
    let _ = cache.get(&"b".to_string());

    let hit_rate = cache.stats().hit_rate();
    assert!((hit_rate - 0.75).abs() < f64::EPSILON);
}

#[test]
fn test_entries_iterator() {
    let cache = CacheBuilder::new()
        .capacity(10)
        .build::<String, i32, LruPolicy<String>>(LruPolicy::new())
        .unwrap();

    cache.insert("a".to_string(), 1, None).unwrap();
    cache.insert("b".to_string(), 2, None).unwrap();
    cache.insert("c".to_string(), 3, None).unwrap();

    let mut entries = cache.entries().unwrap();
    entries.sort_by_key(|(k, _)| k.clone());

    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0], ("a".to_string(), 1));
    assert_eq!(entries[1], ("b".to_string(), 2));
    assert_eq!(entries[2], ("c".to_string(), 3));
}

#[test]
fn test_lfu_eviction() {
    let cache = CacheBuilder::new()
        .capacity(3)
        .build::<String, i32, LfuPolicy<String>>(LfuPolicy::new())
        .unwrap();

    cache.insert("a".to_string(), 1, None).unwrap();
    cache.insert("b".to_string(), 2, None).unwrap();
    cache.insert("c".to_string(), 3, None).unwrap();

    // Access "a" and "c" frequently
    for _ in 0..5 {
        let _ = cache.get(&"a".to_string());
        let _ = cache.get(&"c".to_string());
    }
    let _ = cache.get(&"b".to_string());

    // Should evict "b" (least frequently used)
    cache.insert("d".to_string(), 4, None).unwrap();

    assert!(cache.get(&"b".to_string()).is_err());
    assert_eq!(cache.get(&"a".to_string()).unwrap(), 1);
    assert_eq!(cache.get(&"c".to_string()).unwrap(), 3);
    assert_eq!(cache.get(&"d".to_string()).unwrap(), 4);
}