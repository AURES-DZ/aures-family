//! TTL-respecting DNS cache with statistics

use dashmap::DashMap;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::categories::CategorySet;
use crate::error::Result;
use hickory_proto::rr::{Record, RecordType};

/// A cached DNS entry
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub records: Vec<Record>,
    pub inserted_at: Instant,
    pub ttl: Duration,
    pub categories: CategorySet,
    pub from_upstream: bool,
}

impl CacheEntry {
    #[must_use]
    pub fn new(
        records: Vec<Record>,
        ttl: Duration,
        categories: CategorySet,
        from_upstream: bool,
    ) -> Self {
        Self {
            records,
            inserted_at: Instant::now(),
            ttl,
            categories,
            from_upstream,
        }
    }

    #[must_use]
    pub fn is_expired(&self) -> bool {
        self.inserted_at.elapsed() >= self.ttl
    }

    #[must_use]
    pub fn remaining_ttl(&self) -> Duration {
        let elapsed = self.inserted_at.elapsed();
        if elapsed >= self.ttl {
            Duration::ZERO
        } else {
            self.ttl.checked_sub(elapsed).unwrap()
        }
    }

    #[must_use]
    pub fn record_types(&self) -> Vec<RecordType> {
        self.records
            .iter()
            .map(hickory_proto::rr::Record::record_type)
            .collect()
    }
}

/// Statistics for the cache
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CacheStats {
    pub entries: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub expired_removed: u64,
    pub memory_bytes: usize,
    pub hit_rate: f64,
}

impl CacheStats {
    fn calculate_hit_rate(hits: u64, misses: u64) -> f64 {
        let total = hits + misses;
        if total == 0 {
            0.0
        } else {
            hits as f64 / total as f64
        }
    }
}

/// TTL-respecting DNS cache with LRU eviction
#[derive(Debug)]
pub struct DnsCache {
    entries: Arc<DashMap<String, CacheEntry, ahash::RandomState>>,
    access_order: Arc<RwLock<VecDeque<String>>>,
    max_entries: usize,
    stats: Arc<RwLock<CacheStats>>,
    default_ttl: Duration,
    max_ttl: Duration,
    min_ttl: Duration,
}

impl Default for DnsCache {
    fn default() -> Self {
        Self::new(
            10_000,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        )
    }
}

impl DnsCache {
    /// Create a new DNS cache
    #[must_use]
    pub fn new(
        max_entries: usize,
        default_ttl: Duration,
        max_ttl: Duration,
        min_ttl: Duration,
    ) -> Self {
        Self {
            entries: Arc::new(DashMap::with_hasher(ahash::RandomState::new())),
            access_order: Arc::new(RwLock::new(VecDeque::new())),
            max_entries,
            stats: Arc::new(RwLock::new(CacheStats::default())),
            default_ttl,
            max_ttl,
            min_ttl,
        }
    }

    /// Get a cached entry
    #[must_use]
    pub fn get(&self, domain: &str, record_type: RecordType) -> Option<Vec<Record>> {
        let domain = domain.to_lowercase();

        // Clean expired entries periodically (1% chance on get)
        if fastrand::u8(0..100) == 0 {
            let _ = self.clean_expired();
        }

        let entry = if let Some(e) = self.entries.get(&domain) {
            e
        } else {
            self.record_miss();
            return None;
        };

        if entry.is_expired() {
            drop(entry);
            let _ = self.remove(&domain);
            self.record_miss();
            return None;
        }

        // Filter records by type
        let records: Vec<Record> = entry
            .records
            .iter()
            .filter(|r| r.record_type() == record_type || record_type == RecordType::ANY)
            .cloned()
            .collect();

        if records.is_empty() {
            self.record_miss();
            return None;
        }

        // Update access order for LRU
        self.touch_access(&domain);

        self.record_hit();
        Some(records)
    }

    /// Insert a cache entry
    pub fn insert(&self, domain: String, entry: CacheEntry) -> Result<()> {
        let domain = domain.to_lowercase();

        // Enforce TTL bounds
        let ttl = entry.ttl.clamp(self.min_ttl, self.max_ttl);
        let mut entry = entry;
        entry.ttl = ttl;

        // Evict if at capacity
        if self.entries.len() >= self.max_entries && !self.entries.contains_key(&domain) {
            self.evict_lru();
        }

        // Update access order
        self.touch_access(&domain);

        self.entries.insert(domain, entry);
        Ok(())
    }

    /// Remove a specific entry
    #[must_use]
    pub fn remove(&self, domain: &str) -> bool {
        let domain = domain.to_lowercase();
        let removed = self.entries.remove(&domain).is_some();
        if removed {
            self.remove_from_access_order(&domain);
        }
        removed
    }

    /// Clear all entries
    pub fn clear(&self) {
        self.entries.clear();
        self.access_order.write().clear();
        *self.stats.write() = CacheStats::default();
    }

    /// Clean expired entries
    #[must_use]
    pub fn clean_expired(&self) -> usize {
        let mut removed = 0;
        let mut to_remove = Vec::new();

        for entry in self.entries.iter() {
            if entry.value().is_expired() {
                to_remove.push(entry.key().clone());
            }
        }

        for domain in to_remove {
            self.entries.remove(&domain);
            self.remove_from_access_order(&domain);
            removed += 1;
        }

        let mut stats = self.stats.write();
        stats.expired_removed += removed as u64;
        stats.entries = self.entries.len();
        stats.memory_bytes = self.estimate_memory();

        removed
    }

    /// Get cache statistics
    #[must_use]
    pub fn stats(&self) -> CacheStats {
        let mut stats = self.stats.read().clone();
        stats.entries = self.entries.len();
        stats.memory_bytes = self.estimate_memory();
        stats.hit_rate = CacheStats::calculate_hit_rate(stats.hits, stats.misses);
        stats
    }

    /// Get entry count
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if cache is empty
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Record a cache hit
    fn record_hit(&self) {
        let mut stats = self.stats.write();
        stats.hits += 1;
        stats.hit_rate = CacheStats::calculate_hit_rate(stats.hits, stats.misses);
    }

    /// Record a cache miss
    fn record_miss(&self) {
        let mut stats = self.stats.write();
        stats.misses += 1;
        stats.hit_rate = CacheStats::calculate_hit_rate(stats.hits, stats.misses);
    }

    /// Touch access order for LRU
    fn touch_access(&self, domain: &str) {
        let mut order = self.access_order.write();
        // Remove if already present
        if let Some(pos) = order.iter().position(|d| d == domain) {
            order.remove(pos);
        }
        order.push_front(domain.to_string());
    }

    /// Remove from access order
    fn remove_from_access_order(&self, domain: &str) {
        let mut order = self.access_order.write();
        if let Some(pos) = order.iter().position(|d| d == domain) {
            order.remove(pos);
        }
    }

    /// Evict least recently used entry
    fn evict_lru(&self) {
        let domain = {
            let mut order = self.access_order.write();
            order.pop_back()
        };

        if let Some(domain) = domain {
            self.entries.remove(&domain);
            let mut stats = self.stats.write();
            stats.evictions += 1;
        }
    }

    /// Estimate memory usage
    fn estimate_memory(&self) -> usize {
        // Rough estimate: each entry ~1KB
        self.entries.len() * 1024
    }

    /// Get default TTL
    #[must_use]
    pub const fn default_ttl(&self) -> Duration {
        self.default_ttl
    }

    /// Get max TTL
    #[must_use]
    pub const fn max_ttl(&self) -> Duration {
        self.max_ttl
    }

    /// Get min TTL
    #[must_use]
    pub const fn min_ttl(&self) -> Duration {
        self.min_ttl
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::CategorySet;
    use hickory_proto::rr::{RData, Record, RecordType};
    use std::net::Ipv4Addr;
    use std::time::Duration;

    fn create_test_record() -> Record {
        Record::from_rdata(
            "example.com.".parse().unwrap(),
            300,
            RData::A(hickory_proto::rr::rdata::A(Ipv4Addr::new(93, 184, 216, 34))),
        )
    }

    #[test]
    fn test_cache_insert_and_get() {
        let cache = DnsCache::new(
            100,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        );
        let record = create_test_record();
        let entry = CacheEntry::new(
            vec![record],
            Duration::from_secs(300),
            CategorySet::EMPTY,
            true,
        );

        cache.insert("example.com".to_string(), entry).unwrap();

        let result = cache.get("example.com", RecordType::A);
        assert!(result.is_some());
        assert_eq!(result.unwrap().len(), 1);
    }

    #[test]
    fn test_cache_miss() {
        let cache = DnsCache::new(
            100,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        );

        let result = cache.get("nonexistent.com", RecordType::A);
        assert!(result.is_none());
    }

    #[test]
    fn test_cache_expiration() {
        let cache = DnsCache::new(
            100,
            Duration::from_millis(10),
            Duration::from_hours(24),
            Duration::from_millis(1),
        );
        let record = create_test_record();
        let entry = CacheEntry::new(
            vec![record],
            Duration::from_millis(10),
            CategorySet::EMPTY,
            true,
        );

        cache.insert("expire.com".to_string(), entry).unwrap();

        let result = cache.get("expire.com", RecordType::A);
        assert!(result.is_some());

        std::thread::sleep(Duration::from_millis(20));

        let result = cache.get("expire.com", RecordType::A);
        assert!(result.is_none());
    }

    #[test]
    fn test_cache_eviction() {
        let cache = DnsCache::new(
            2,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        );

        let record = create_test_record();

        cache
            .insert(
                "a.com".to_string(),
                CacheEntry::new(
                    vec![record.clone()],
                    Duration::from_secs(300),
                    CategorySet::EMPTY,
                    true,
                ),
            )
            .unwrap();
        cache
            .insert(
                "b.com".to_string(),
                CacheEntry::new(
                    vec![record.clone()],
                    Duration::from_secs(300),
                    CategorySet::EMPTY,
                    true,
                ),
            )
            .unwrap();

        // Access a.com to make it recent
        let _ = cache.get("a.com", RecordType::A);

        // Insert c.com - should evict b.com (LRU)
        cache
            .insert(
                "c.com".to_string(),
                CacheEntry::new(
                    vec![record],
                    Duration::from_secs(300),
                    CategorySet::EMPTY,
                    true,
                ),
            )
            .unwrap();

        assert!(cache.get("a.com", RecordType::A).is_some());
        assert!(cache.get("b.com", RecordType::A).is_none()); // evicted
        assert!(cache.get("c.com", RecordType::A).is_some());
    }

    #[test]
    fn test_cache_stats() {
        let cache = DnsCache::new(
            100,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        );
        let record = create_test_record();

        cache
            .insert(
                "stats.com".to_string(),
                CacheEntry::new(
                    vec![record],
                    Duration::from_secs(300),
                    CategorySet::EMPTY,
                    true,
                ),
            )
            .unwrap();

        // Debug: check what get returns
        let r1 = cache.get("stats.com", RecordType::A);
        eprintln!("First get: {:?}", r1.is_some());
        let r2 = cache.get("stats.com", RecordType::A);
        eprintln!("Second get: {:?}", r2.is_some());
        let r3 = cache.get("missing.com", RecordType::A);
        eprintln!("Third get: {:?}", r3.is_some());

        let stats = cache.stats();
        eprintln!(
            "Stats before assert: hits={}, misses={}",
            stats.hits, stats.misses
        );
        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 1);
        assert!((stats.hit_rate - 2.0 / 3.0).abs() < 0.01);
    }

    #[test]
    fn test_ttl_clamping() {
        let cache = DnsCache::new(
            100,
            Duration::from_secs(300),
            Duration::from_secs(600),
            Duration::from_secs(60),
        );
        let record = create_test_record();

        // TTL too high - should be clamped to max_ttl (600)
        let entry = CacheEntry::new(
            vec![record.clone()],
            Duration::from_secs(1000),
            CategorySet::EMPTY,
            true,
        );
        cache.insert("high.com".to_string(), entry).unwrap();

        // TTL too low - should be clamped to min_ttl (60)
        let entry = CacheEntry::new(
            vec![record],
            Duration::from_secs(10),
            CategorySet::EMPTY,
            true,
        );
        cache.insert("low.com".to_string(), entry).unwrap();

        // Both should be in cache
        assert!(cache.get("high.com", RecordType::A).is_some());
        assert!(cache.get("low.com", RecordType::A).is_some());
    }

    #[test]
    fn test_case_insensitive() {
        let cache = DnsCache::new(
            100,
            Duration::from_secs(300),
            Duration::from_hours(24),
            Duration::from_secs(1),
        );
        let record = create_test_record();
        let entry = CacheEntry::new(
            vec![record],
            Duration::from_secs(300),
            CategorySet::EMPTY,
            true,
        );

        cache.insert("Example.COM".to_string(), entry).unwrap();

        assert!(cache.get("example.com", RecordType::A).is_some());
        assert!(cache.get("EXAMPLE.COM", RecordType::A).is_some());
    }
}
