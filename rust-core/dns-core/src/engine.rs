//! DNS Engine - Main entry point for DNS filtering

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hickory_proto::op::{Message, MessageType, OpCode, ResponseCode};
use hickory_proto::rr::{Record, RecordType};
use parking_lot::RwLock;
use tokio::sync::RwLock as AsyncRwLock;
use tracing::{debug, info, warn};

use crate::cache::{CacheStats, DnsCache};
use crate::error::{DnsError, Result};
use crate::matcher::{DomainMatcher, RuleAction};
use crate::policy::{PolicyRegistry, TenantPolicy};

/// Configuration for the DNS engine
#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub cache_size: usize,
    pub cache_default_ttl: Duration,
    pub cache_max_ttl: Duration,
    pub cache_min_ttl: Duration,
    pub matcher_bloom_capacity: usize,
    pub matcher_bloom_fpp: f64,
    pub max_concurrent_queries: usize,
    pub query_timeout: Duration,
    pub enable_dnssec: bool,
    pub upstream_servers: Vec<String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            cache_size: 10_000,
            cache_default_ttl: Duration::from_secs(300),
            cache_max_ttl: Duration::from_hours(24), // 24 hours
            cache_min_ttl: Duration::from_secs(1),
            matcher_bloom_capacity: 100_000,
            matcher_bloom_fpp: 0.01,
            max_concurrent_queries: 1000,
            query_timeout: Duration::from_secs(5),
            enable_dnssec: false,
            upstream_servers: vec!["1.1.1.1:53".to_string(), "8.8.8.8:53".to_string()],
        }
    }
}

/// Statistics for the DNS engine
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EngineStats {
    pub queries_total: u64,
    pub queries_allowed: u64,
    pub queries_blocked: u64,
    pub queries_logged: u64,
    pub queries_redirected: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub cache_hit_rate: f64,
    pub upstream_queries: u64,
    pub upstream_errors: u64,
    pub avg_latency_ms: f64,
    pub active_tenants: usize,
    pub cache_stats: CacheStats,
}

/// Health status of the DNS engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineHealth {
    pub healthy: bool,
    pub cache_healthy: bool,
    pub matcher_healthy: bool,
    pub upstream_healthy: bool,
    pub policy_registry_healthy: bool,
    pub last_check: chrono::DateTime<chrono::Utc>,
    pub issues: Vec<String>,
}

/// Main DNS filtering engine
#[derive(Debug)]
pub struct DnsEngine {
    config: EngineConfig,
    cache: Arc<DnsCache>,
    policy_registry: Arc<PolicyRegistry>,
    global_matcher: Arc<DomainMatcher>,
    stats: Arc<AsyncRwLock<EngineStats>>,
    health: Arc<RwLock<EngineHealth>>,
    start_time: Instant,
}

impl DnsEngine {
    /// Create a new DNS engine with default configuration
    #[must_use]
    pub fn new(config: EngineConfig) -> Self {
        let cache = Arc::new(DnsCache::new(
            config.cache_size,
            config.cache_default_ttl,
            config.cache_max_ttl,
            config.cache_min_ttl,
        ));

        let global_matcher = Arc::new(DomainMatcher::with_bloom(
            config.matcher_bloom_capacity,
            config.matcher_bloom_fpp,
        ));

        let policy_registry = Arc::new(PolicyRegistry::new());
        let stats = Arc::new(AsyncRwLock::new(EngineStats::default()));
        let health = Arc::new(RwLock::new(EngineHealth {
            healthy: true,
            cache_healthy: true,
            matcher_healthy: true,
            upstream_healthy: true,
            policy_registry_healthy: true,
            last_check: chrono::Utc::now(),
            issues: Vec::new(),
        }));

        Self {
            config,
            cache,
            policy_registry,
            global_matcher,
            stats,
            health,
            start_time: Instant::now(),
        }
    }

    /// Create a new DNS engine with default config
    #[must_use]
    pub fn new_default() -> Self {
        Self::new(EngineConfig::default())
    }

    /// Process a DNS query
    pub async fn process_query(&self, query: &Message, tenant_id: &str) -> Result<Message> {
        let start = Instant::now();

        // Update stats
        self.increment_queries_total().await;

        // Get tenant policy
        let policy = self
            .policy_registry
            .get_policy(tenant_id)
            .ok_or_else(|| DnsError::not_found(format!("Tenant policy not found: {tenant_id}")))?;

        // Extract question
        let question = query
            .queries()
            .first()
            .ok_or_else(|| DnsError::invalid_input("No question in query"))?;
        let domain = question.name().to_string();
        let record_type = question.query_type();

        debug!(tenant = %tenant_id, domain = %domain, type = ?record_type, "Processing query");

        // Check cache first
        if let Some(cached_records) = self.cache.get(&domain, record_type) {
            self.increment_cache_hits().await;
            return self.build_response(query, cached_records, ResponseCode::NoError);
        }

        self.increment_cache_misses().await;

        // Check tenant policy
        let match_result = policy.check_domain(&domain);

        // Handle match result
        let response = match match_result.action {
            RuleAction::Allow => {
                self.increment_queries_allowed().await;
                self.resolve_upstream(&domain, record_type).await?
            }
            RuleAction::Deny => {
                self.increment_queries_blocked().await;
                self.build_blocked_response(query, &policy.filter_policy.blocked_response)?
            }
            RuleAction::Log => {
                self.increment_queries_logged().await;
                info!(tenant = %tenant_id, domain = %domain, categories = ?match_result.categories, "Logged query");
                self.resolve_upstream(&domain, record_type).await?
            }
            RuleAction::Redirect => {
                self.increment_queries_redirected().await;
                // For now, treat as blocked
                self.build_blocked_response(query, &policy.filter_policy.blocked_response)?
            }
        };

        // Update latency stats
        let latency = start.elapsed().as_millis() as f64;
        self.update_avg_latency(latency).await;

        Ok(response)
    }

    /// Resolve a query upstream (placeholder - would use hickory-resolver in production)
    async fn resolve_upstream(&self, domain: &str, _record_type: RecordType) -> Result<Message> {
        self.increment_upstream_queries().await;

        // This is a placeholder - in production, use hickory-resolver
        // For now, return a basic response
        let mut response = Message::new();
        response.set_message_type(MessageType::Response);
        response.set_op_code(OpCode::Query);
        response.set_response_code(ResponseCode::NoError);
        response.set_id(0); // Would be set from query

        // Add a dummy answer for testing
        warn!(
            "Upstream resolution not fully implemented - returning empty response for {}",
            domain
        );

        Ok(response)
    }

    /// Build a blocked response
    fn build_blocked_response(
        &self,
        query: &Message,
        blocked_response: &crate::policy::BlockedResponse,
    ) -> Result<Message> {
        let mut response = Message::new();
        response.set_message_type(MessageType::Response);
        response.set_op_code(OpCode::Query);
        response.set_id(query.id());

        match blocked_response {
            crate::policy::BlockedResponse::NxDomain => {
                response.set_response_code(ResponseCode::NXDomain);
            }
            crate::policy::BlockedResponse::Refused => {
                response.set_response_code(ResponseCode::Refused);
            }
            crate::policy::BlockedResponse::ZeroIp => {
                response.set_response_code(ResponseCode::NoError);
                // Would add 0.0.0.0 A record
            }
            crate::policy::BlockedResponse::LocalBlockPage => {
                response.set_response_code(ResponseCode::NoError);
                // Would add local block page IP
            }
        }

        Ok(response)
    }

    /// Build a response with records
    fn build_response(
        &self,
        query: &Message,
        records: Vec<Record>,
        rcode: ResponseCode,
    ) -> Result<Message> {
        let mut response = Message::new();
        response.set_message_type(MessageType::Response);
        response.set_op_code(OpCode::Query);
        response.set_response_code(rcode);
        response.set_id(query.id());

        for record in records {
            response.add_answer(record);
        }

        Ok(response)
    }

    /// Add a tenant policy
    pub fn set_tenant_policy(&self, policy: Arc<TenantPolicy>) {
        self.policy_registry.set_policy(policy);
    }

    /// Remove a tenant policy
    #[must_use]
    pub fn remove_tenant_policy(&self, tenant_id: &str) -> bool {
        self.policy_registry.remove_policy(tenant_id)
    }

    /// Get engine statistics
    pub async fn stats(&self) -> EngineStats {
        let mut stats = self.stats.read().await.clone();
        stats.cache_stats = self.cache.stats();
        stats.active_tenants = self.policy_registry.len();
        stats
    }

    /// Get engine health
    #[must_use]
    pub fn health(&self) -> EngineHealth {
        let mut health = self.health.read().clone();
        health.last_check = chrono::Utc::now();

        // Check cache health
        let cache_stats = self.cache.stats();
        health.cache_healthy = cache_stats.entries < self.config.cache_size;

        // Check matcher health
        let matcher_stats = self.global_matcher.stats();
        health.matcher_healthy = matcher_stats.trie_nodes > 0;

        // Overall health
        health.healthy = health.cache_healthy
            && health.matcher_healthy
            && health.upstream_healthy
            && health.policy_registry_healthy;

        health
    }

    /// Clear cache
    pub fn clear_cache(&self) {
        self.cache.clear();
    }

    /// Clean expired cache entries
    #[must_use]
    pub fn clean_cache(&self) -> usize {
        self.cache.clean_expired()
    }

    /// Get cache reference
    #[must_use]
    pub fn cache(&self) -> Arc<DnsCache> {
        self.cache.clone()
    }

    /// Get global matcher reference
    #[must_use]
    pub fn global_matcher(&self) -> Arc<DomainMatcher> {
        self.global_matcher.clone()
    }

    /// Get policy registry reference
    #[must_use]
    pub fn policy_registry(&self) -> Arc<PolicyRegistry> {
        self.policy_registry.clone()
    }

    /// Get uptime
    #[must_use]
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }

    // Stats increment helpers
    async fn increment_queries_total(&self) {
        let mut stats = self.stats.write().await;
        stats.queries_total += 1;
    }

    async fn increment_queries_allowed(&self) {
        let mut stats = self.stats.write().await;
        stats.queries_allowed += 1;
    }

    async fn increment_queries_blocked(&self) {
        let mut stats = self.stats.write().await;
        stats.queries_blocked += 1;
    }

    async fn increment_queries_logged(&self) {
        let mut stats = self.stats.write().await;
        stats.queries_logged += 1;
    }

    async fn increment_queries_redirected(&self) {
        let mut stats = self.stats.write().await;
        stats.queries_redirected += 1;
    }

    async fn increment_cache_hits(&self) {
        let mut stats = self.stats.write().await;
        stats.cache_hits += 1;
    }

    async fn increment_cache_misses(&self) {
        let mut stats = self.stats.write().await;
        stats.cache_misses += 1;
    }

    async fn increment_upstream_queries(&self) {
        let mut stats = self.stats.write().await;
        stats.upstream_queries += 1;
    }

    async fn update_avg_latency(&self, latency_ms: f64) {
        let mut stats = self.stats.write().await;
        let total = stats.queries_total as f64;
        if total > 0.0 {
            stats.avg_latency_ms =
                f64::mul_add(stats.avg_latency_ms, total - 1.0, latency_ms) / total;
        } else {
            stats.avg_latency_ms = latency_ms;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::{Category, CategorySet};
    use crate::policy::{DomainLists, FilterPolicy, PolicyCompiler};
    use hickory_proto::op::Message;
    use hickory_proto::rr::RecordType;

    #[tokio::test]
    async fn test_engine_creation() {
        let engine = DnsEngine::new_default();
        assert!(engine.health().healthy);
    }

    #[tokio::test]
    async fn test_engine_stats() {
        let engine = DnsEngine::new_default();
        let stats = engine.stats().await;
        assert_eq!(stats.queries_total, 0);
        assert_eq!(stats.active_tenants, 0);
    }

    #[tokio::test]
    async fn test_tenant_policy() {
        let engine = DnsEngine::new_default();

        // Create a filter policy
        let filter_policy = FilterPolicy {
            tenant_id: "test-tenant".to_string(),
            enabled_categories: CategorySet::from_iter([Category::Malware, Category::Phishing]),
            ..Default::default()
        };

        // Create domain lists
        let mut domain_lists = DomainLists::default();
        domain_lists
            .by_category
            .insert(Category::Malware, vec!["malware.com".to_string()]);
        domain_lists
            .by_category
            .insert(Category::Phishing, vec!["phishing.com".to_string()]);

        // Compile tenant policy
        let tenant_policy = PolicyCompiler::compile(filter_policy, domain_lists).unwrap();
        engine.set_tenant_policy(Arc::new(tenant_policy));

        let stats = engine.stats().await;
        assert_eq!(stats.active_tenants, 1);
    }

    #[tokio::test]
    async fn test_cache_integration() {
        let engine = DnsEngine::new_default();

        // Manually add to cache
        let cache = engine.cache();
        let record = create_test_record();
        let entry = crate::cache::CacheEntry::new(
            vec![record],
            Duration::from_secs(300),
            CategorySet::EMPTY,
            true,
        );
        cache.insert("cached.com".to_string(), entry).unwrap();

        // Verify cache has it
        assert!(cache.get("cached.com", RecordType::A).is_some());
    }

    fn create_test_record() -> Record {
        Record::from_rdata(
            "example.com.".parse().unwrap(),
            300,
            hickory_proto::rr::RData::A(hickory_proto::rr::rdata::A(std::net::Ipv4Addr::new(
                93, 184, 216, 34,
            ))),
        )
    }
}
