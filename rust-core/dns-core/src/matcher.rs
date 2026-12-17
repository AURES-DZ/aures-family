//! Domain matching using reverse Trie + Hash + optional Bloom filter

use ahash::AHasher;
use bloom::{BloomFilter, ASMS};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::sync::Arc;

use crate::categories::CategorySet;
use crate::error::{DnsError, Result};

/// Type of match result
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchType {
    /// Exact domain match
    Exact,
    /// Subdomain match (wildcard)
    Subdomain,
    /// No match
    None,
}

/// Result of a domain match
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchResult {
    pub matched: bool,
    pub match_type: MatchType,
    pub categories: CategorySet,
    pub rule_id: Option<String>,
    pub action: RuleAction,
}

/// Action to take on match
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    Allow,
    Deny,
    Log,
    Redirect,
}

/// A node in the reverse domain Trie
#[derive(Debug, Default)]
struct TrieNode {
    children: HashMap<String, Self, BuildHasherDefault<AHasher>>,
    categories: CategorySet,
    rule_ids: SmallVec<[String; 4]>,
    is_terminal: bool,
}

/// Type alias for the exact map to reduce type complexity
type ExactMap =
    Arc<RwLock<HashMap<String, (CategorySet, SmallVec<[String; 4]>), BuildHasherDefault<AHasher>>>>;

/// Domain matcher using reverse Trie + Hash + optional Bloom filter
pub struct DomainMatcher {
    trie: Arc<RwLock<TrieNode>>,
    exact_map: ExactMap,
    bloom: Option<Arc<RwLock<BloomFilter>>>, // For fast negative checks
    bloom_capacity: usize,
    bloom_fpp: f64,
}

impl Default for DomainMatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl DomainMatcher {
    /// Create a new domain matcher
    #[must_use]
    pub fn new() -> Self {
        Self {
            trie: Arc::new(RwLock::new(TrieNode::default())),
            exact_map: Arc::new(RwLock::new(HashMap::default())),
            bloom: None,
            bloom_capacity: 100_000,
            bloom_fpp: 0.01,
        }
    }

    /// Create a new domain matcher with Bloom filter
    #[must_use]
    pub fn with_bloom(capacity: usize, fpp: f64) -> Self {
        let bloom = BloomFilter::with_rate(fpp as f32, capacity as u32);
        Self {
            trie: Arc::new(RwLock::new(TrieNode::default())),
            exact_map: Arc::new(RwLock::new(HashMap::default())),
            bloom: Some(Arc::new(RwLock::new(bloom))),
            bloom_capacity: capacity,
            bloom_fpp: fpp,
        }
    }

    /// Add a domain to the matcher
    pub fn add_domain(
        &self,
        domain: &str,
        categories: CategorySet,
        rule_id: Option<String>,
    ) -> Result<()> {
        let domain = Self::normalize_domain(domain);
        if domain.is_empty() {
            return Err(DnsError::invalid_input("Empty domain"));
        }

        // Add to exact map for O(1) exact lookups
        {
            let mut map = self.exact_map.write();
            let entry = map
                .entry(domain.clone())
                .or_insert((CategorySet::EMPTY, SmallVec::new()));
            entry.0 = entry.0.union(categories);
            if let Some(id) = &rule_id {
                entry.1.push(id.clone());
            }
        }

        // Add to Trie for subdomain matching
        {
            let mut trie = self.trie.write();
            let mut node = &mut *trie;
            for label in domain.split('.').rev() {
                node = node.children.entry(label.to_string()).or_default();
            }
            node.categories = node.categories.union(categories);
            node.is_terminal = true;
            if let Some(id) = &rule_id {
                node.rule_ids.push(id.clone());
            }
        }

        // Add to Bloom filter if enabled
        if let Some(bloom) = &self.bloom {
            ASMS::insert(&mut *bloom.write(), &domain);
        }

        Ok(())
    }

    /// Remove a domain from the matcher
    pub fn remove_domain(&self, domain: &str) -> Result<bool> {
        let domain = Self::normalize_domain(domain);
        let mut removed = false;

        // Remove from exact map
        {
            let mut map = self.exact_map.write();
            if map.remove(&domain).is_some() {
                removed = true;
            }
        }

        // Note: Trie removal is complex (need to clean up empty nodes).
        // For simplicity, we mark as non-terminal and clear categories.
        // Full Trie cleanup can be done periodically.
        {
            let mut trie = self.trie.write();
            let mut node = &mut *trie;
            for label in domain.split('.').rev() {
                if let Some(child) = node.children.get_mut(label) {
                    node = child;
                } else {
                    return Ok(removed);
                }
            }
            node.categories = CategorySet::EMPTY;
            node.rule_ids.clear();
            node.is_terminal = false;
            removed = true;
        }

        // Note: Bloom filter doesn't support removal. We'd need a counting Bloom filter.
        // For now, we accept false positives from Bloom (safe - just means extra Trie lookup).

        Ok(removed)
    }

    /// Match a domain against the rules
    #[must_use]
    pub fn match_domain(&self, domain: &str) -> MatchResult {
        let domain = Self::normalize_domain(domain);
        if domain.is_empty() {
            return MatchResult::none();
        }

        // Fast path: check exact map first
        {
            let map = self.exact_map.read();
            if let Some((categories, rule_ids)) = map.get(&domain) {
                return MatchResult {
                    matched: true,
                    match_type: MatchType::Exact,
                    categories: *categories,
                    rule_id: rule_ids.first().cloned(),
                    action: if categories.contains(crate::categories::Category::Adult) {
                        RuleAction::Deny
                    } else {
                        RuleAction::Allow
                    },
                };
            }
        }

        // Check Bloom filter for fast negative
        if let Some(bloom) = &self.bloom {
            if !ASMS::contains(&*bloom.read(), &domain) {
                return MatchResult::none();
            }
        }

        // Trie walk for subdomain matching
        let trie = self.trie.read();
        let mut node = &*trie;
        let mut best_match: Option<(CategorySet, Option<String>, MatchType)> = None;

        for label in domain.split('.').rev() {
            if let Some(child) = node.children.get(label) {
                node = child;
                if node.is_terminal || !node.categories.is_empty() {
                    best_match = Some((
                        node.categories,
                        node.rule_ids.first().cloned(),
                        MatchType::Subdomain,
                    ));
                }
            } else {
                break;
            }
        }

        if let Some((categories, rule_id, match_type)) = best_match {
            MatchResult {
                matched: true,
                match_type,
                categories,
                rule_id,
                action: if categories.contains(crate::categories::Category::Adult) {
                    RuleAction::Deny
                } else {
                    RuleAction::Allow
                },
            }
        } else {
            MatchResult::none()
        }
    }

    /// Get statistics
    #[must_use]
    pub fn stats(&self) -> MatcherStats {
        let trie = self.trie.read();
        let map = self.exact_map.read();
        MatcherStats {
            trie_nodes: count_trie_nodes(&trie),
            exact_entries: map.len(),
            bloom_enabled: self.bloom.is_some(),
        }
    }

    /// Clear all entries
    pub fn clear(&self) {
        *self.trie.write() = TrieNode::default();
        self.exact_map.write().clear();
        if let Some(bloom) = &self.bloom {
            // Recreate bloom filter
            *bloom.write() =
                BloomFilter::with_rate(self.bloom_fpp as f32, self.bloom_capacity as u32);
        }
    }

    fn normalize_domain(domain: &str) -> String {
        domain
            .trim()
            .to_lowercase()
            .trim_end_matches('.')
            .to_string()
    }
}

impl std::fmt::Debug for DomainMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DomainMatcher")
            .field("bloom_enabled", &self.bloom.is_some())
            .field("bloom_capacity", &self.bloom_capacity)
            .field("bloom_fpp", &self.bloom_fpp)
            .finish()
    }
}

impl MatchResult {
    #[must_use]
    pub const fn none() -> Self {
        Self {
            matched: false,
            match_type: MatchType::None,
            categories: CategorySet::EMPTY,
            rule_id: None,
            action: RuleAction::Allow,
        }
    }

    #[must_use]
    pub const fn deny(categories: CategorySet, rule_id: Option<String>) -> Self {
        Self {
            matched: true,
            match_type: MatchType::Exact,
            categories,
            rule_id,
            action: RuleAction::Deny,
        }
    }

    #[must_use]
    pub const fn allow(categories: CategorySet, rule_id: Option<String>) -> Self {
        Self {
            matched: true,
            match_type: MatchType::Exact,
            categories,
            rule_id,
            action: RuleAction::Allow,
        }
    }
}

/// Statistics for the matcher
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatcherStats {
    pub trie_nodes: usize,
    pub exact_entries: usize,
    pub bloom_enabled: bool,
}

fn count_trie_nodes(node: &TrieNode) -> usize {
    1 + node.children.values().map(count_trie_nodes).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::{Category, CategorySet};

    #[test]
    fn test_exact_match() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Malware);
        matcher
            .add_domain("malware.example.com", cats, Some("rule1".to_string()))
            .unwrap();

        let result = matcher.match_domain("malware.example.com");
        assert!(result.matched);
        assert_eq!(result.match_type, MatchType::Exact);
        assert!(result.categories.contains(Category::Malware));
    }

    #[test]
    fn test_subdomain_match() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Ads);
        matcher
            .add_domain("ads.example.com", cats, Some("rule2".to_string()))
            .unwrap();

        let result = matcher.match_domain("sub.ads.example.com");
        assert!(result.matched);
        assert_eq!(result.match_type, MatchType::Subdomain);
        assert!(result.categories.contains(Category::Ads));
    }

    #[test]
    fn test_no_match() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Malware);
        matcher.add_domain("bad.com", cats, None).unwrap();

        let result = matcher.match_domain("good.com");
        assert!(!result.matched);
        assert_eq!(result.match_type, MatchType::None);
    }

    #[test]
    fn test_case_insensitive() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Phishing);
        matcher
            .add_domain("Phishing.Example.COM", cats, None)
            .unwrap();

        let result = matcher.match_domain("phishing.example.com");
        assert!(result.matched);
    }

    #[test]
    fn test_multiple_categories() {
        let matcher = DomainMatcher::new();
        let mut cats = CategorySet::EMPTY;
        cats.insert(Category::Malware);
        cats.insert(Category::Phishing);
        matcher.add_domain("multi.com", cats, None).unwrap();

        let result = matcher.match_domain("multi.com");
        assert!(result.matched);
        assert!(result.categories.contains(Category::Malware));
        assert!(result.categories.contains(Category::Phishing));
        assert_eq!(result.categories.count(), 2);
    }

    #[test]
    fn test_remove_domain() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Malware);
        matcher.add_domain("remove.com", cats, None).unwrap();

        let result = matcher.match_domain("remove.com");
        assert!(result.matched);

        matcher.remove_domain("remove.com").unwrap();

        let result = matcher.match_domain("remove.com");
        assert!(!result.matched);
    }

    #[test]
    fn test_bloom_filter() {
        let matcher = DomainMatcher::with_bloom(1000, 0.01);
        let cats = CategorySet::from(Category::Ads);
        matcher.add_domain("bloom.example.com", cats, None).unwrap();

        // Should match
        let result = matcher.match_domain("bloom.example.com");
        assert!(result.matched);

        // Should not match (Bloom says no)
        let result = matcher.match_domain("notinbloom.example.com");
        assert!(!result.matched);
    }

    #[test]
    fn test_stats() {
        let matcher = DomainMatcher::new();
        let cats = CategorySet::from(Category::Malware);
        matcher.add_domain("a.com", cats, None).unwrap();
        matcher.add_domain("b.a.com", cats, None).unwrap();

        let stats = matcher.stats();
        assert_eq!(stats.exact_entries, 2);
        assert!(stats.trie_nodes >= 3); // root + a + com + b
    }
}
