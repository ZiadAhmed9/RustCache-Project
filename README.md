# RustCache

[![CI](https://github.com/username/rustcache/actions/workflows/ci.yml/badge.svg)](https://github.com/username/rustcache/actions/workflows/ci.yml)

A high-performance, thread-safe, in-memory caching library for Rust.

## Features

- **Generic** â€” Cache any `Clone` type with any `Hash + Eq` key
- **TTL Expiration** â€” Automatic time-based entry expiration
- **Eviction Policies** â€” Pluggable LRU and LFU eviction strategies
- **Thread-Safe** â€” Safe concurrent access via `Arc` and `RwLock`
- **Async Support** â€” Tokio-based async API with background cleanup
- **Builder Pattern** â€” Ergonomic cache configuration
- **Statistics** â€” Track hits, misses, evictions, and more

## Quick Start

Add `rustcache` to your `Cargo.toml`:

```toml
[dependencies]
rustcache = { git = ""https://github.com/username/rustcache"" }
```

### Synchronous API

```rust
use rustcache::builder::CacheBuilder;
use rustcache::policy::lru::LruPolicy;
use std::time::Duration;

fn main() {
    let cache = CacheBuilder::new()
        .capacity(1000)
        .default_ttl(Duration::from_secs(300))
        .build(LruPolicy::new())
        .unwrap();

    // Insert a value
    cache.insert(""user:1"".to_string(), ""Alice"".to_string(), None).unwrap();

    // Retrieve it
    let name = cache.get(&""user:1"".to_string()).unwrap();
    assert_eq!(name, ""Alice"");

    // Check statistics
    println!(""Hit rate: {:.1}%"", cache.stats().hit_rate() * 100.0);
}
```

### Async API

```rust
use rustcache::async_cache::AsyncCache;
use rustcache::policy::lru::LruPolicy;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let cache: AsyncCache<String, String, LruPolicy<String>> =
        AsyncCache::new(1000, LruPolicy::new());

    // Spawn background cleanup every 30 seconds
    let _cleanup = cache.spawn_cleanup_task(Duration::from_secs(30));

    cache.insert(""session:abc"".to_string(), ""data"".to_string(), 
                 Some(Duration::from_secs(3600))).await.unwrap();

    let data = cache.get(&""session:abc"".to_string()).await.unwrap();
    println!(""Session data: {}"", data);
}
```

## Eviction Policies

RustCache supports pluggable eviction policies via the `EvictionPolicy` trait:

| Policy | Description | Best For |
|--------|-------------|----------|
| `LruPolicy` | Least Recently Used | General-purpose caching |
| `LfuPolicy` | Least Frequently Used | Frequency-biased workloads |

### Custom Policies

Implement the `EvictionPolicy` trait to create your own:

```rust
use rustcache::policy::EvictionPolicy;

struct MyPolicy { /* ... */ }

impl EvictionPolicy<String> for MyPolicy {
    fn on_access(&mut self, key: &String) { /* ... */ }
    fn on_insert(&mut self, key: String) { /* ... */ }
    fn on_remove(&mut self, key: &String) { /* ... */ }
    fn evict(&mut self) -> Option<String> { /* ... */ }
    fn clear(&mut self) { /* ... */ }
    fn len(&self) -> usize { /* ... */ }
}
```

## Benchmarks

Run benchmarks with:

```bash
cargo bench
```

## License

MIT