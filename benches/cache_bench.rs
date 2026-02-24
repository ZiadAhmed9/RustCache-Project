use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rustcache::cache::Cache;
use rustcache::policy::lru::LruPolicy;
use std::time::Duration;

fn bench_insert(c: &mut Criterion) {
    c.bench_function("insert 1000 entries", |b| {
        b.iter(|| {
            let cache: Cache<String, i32, LruPolicy<String>> =
                Cache::new(10_000, LruPolicy::new());
            for i in 0..1000 {
                cache
                    .insert(format!("key-{}", i), black_box(i), None)
                    .unwrap();
            }
        });
    });
}

fn bench_get_hit(c: &mut Criterion) {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10_000, LruPolicy::new());
    for i in 0..1000 {
        cache.insert(format!("key-{}", i), i, None).unwrap();
    }

    c.bench_function("get (hit) 1000 entries", |b| {
        b.iter(|| {
            for i in 0..1000 {
                let _ = cache.get(black_box(&format!("key-{}", i)));
            }
        });
    });
}

fn bench_get_miss(c: &mut Criterion) {
    let cache: Cache<String, i32, LruPolicy<String>> = Cache::new(10, LruPolicy::new());

    c.bench_function("get (miss) 1000 lookups", |b| {
        b.iter(|| {
            for i in 0..1000 {
                let _ = cache.get(black_box(&format!("miss-{}", i)));
            }
        });
    });
}

fn bench_insert_with_eviction(c: &mut Criterion) {
    c.bench_function("insert with eviction (cap=100)", |b| {
        b.iter(|| {
            let cache: Cache<String, i32, LruPolicy<String>> =
                Cache::new(100, LruPolicy::new());
            for i in 0..1000 {
                cache
                    .insert(format!("key-{}", i), black_box(i), None)
                    .unwrap();
            }
        });
    });
}

fn bench_insert_with_ttl(c: &mut Criterion) {
    c.bench_function("insert with TTL", |b| {
        b.iter(|| {
            let cache: Cache<String, i32, LruPolicy<String>> =
                Cache::new(10_000, LruPolicy::new());
            let ttl = Duration::from_secs(60);
            for i in 0..1000 {
                cache
                    .insert(format!("key-{}", i), black_box(i), Some(ttl))
                    .unwrap();
            }
        });
    });
}

criterion_group!(
    benches,
    bench_insert,
    bench_get_hit,
    bench_get_miss,
    bench_insert_with_eviction,
    bench_insert_with_ttl,
);
criterion_main!(benches);