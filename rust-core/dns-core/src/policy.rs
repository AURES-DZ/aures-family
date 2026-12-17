//! Filter policies and tenant policy snapshots

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::categories::{Category, CategorySet};
use crate::error::Result;
use crate::matcher::DomainMatcher;
use crate::rules::RuleSet;

/// Filter policy for a tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterPolicy {
    pub tenant_id: String,
    pub version: u64,
    pub epoch: u64,
    pub enabled_categories: CategorySet,
    pub disabled_categories: CategorySet,
    pub custom_rules: RuleSet,
    pub safe_search_enabled: bool,
    pub safe_search_strict: bool,
    pub blocked_response: BlockedResponse,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Default for FilterPolicy {
    fn default() -> Self {
        let now = chrono::Utc::now();
        Self {
            tenant_id: String::new(),
            version: 1,
            epoch: 1,
            enabled_categories: CategorySet::EMPTY,
            disabled_categories: CategorySet::EMPTY,
            custom_rules: RuleSet::new(),
            safe_search_enabled: true,
            safe_search_strict: false,
            blocked_response: BlockedResponse::NxDomain,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Response type for blocked domains
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockedResponse {
    NxDomain,
    Refused,
    ZeroIp,
    LocalBlockPage,
}

/// A policy snapshot for atomic updates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicySnapshot {
    pub tenant_id: String,
    pub version: u64,
    pub epoch: u64,
    pub policy_hash: String,       // SHA256 of policy for integrity
    pub signature: Option<String>, // Ed25519 signature
    pub filter_policy: FilterPolicy,
    pub domain_lists: DomainLists,
    pub effective_at: chrono::DateTime<chrono::Utc>,
}

/// Domain lists by category
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DomainLists {
    pub by_category: HashMap<Category, Vec<String>>,
    pub allowlist: Vec<String>,
    pub denylist: Vec<String>,
    pub list_versions: HashMap<String, String>, // source -> version
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Tenant policy with compiled matcher
pub struct TenantPolicy {
    pub filter_policy: FilterPolicy,
    pub matcher: Arc<DomainMatcher>,
    pub compiled_at: chrono::DateTime<chrono::Utc>,
}

impl std::fmt::Debug for TenantPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TenantPolicy")
            .field("tenant_id", &self.filter_policy.tenant_id)
            .field("version", &self.filter_policy.version)
            .field("epoch", &self.filter_policy.epoch)
            .field("compiled_at", &self.compiled_at)
            .finish()
    }
}

impl TenantPolicy {
    /// Create a new tenant policy from a filter policy
    pub fn from_filter_policy(filter_policy: FilterPolicy) -> Result<Self> {
        let matcher = Arc::new(DomainMatcher::new());

        // Add domain lists to matcher (custom rules are handled separately)
        // The custom rules will be added via the matcher when checking domains

        Ok(Self {
            filter_policy,
            matcher,
            compiled_at: chrono::Utc::now(),
        })
    }

    /// Check if a domain is allowed
    #[must_use]
    pub fn check_domain(&self, domain: &str) -> crate::matcher::MatchResult {
        // First check custom rules
        if let Some((action, rule)) = self.filter_policy.custom_rules.resolve(domain) {
            match action {
                crate::matcher::RuleAction::Allow => {
                    return crate::matcher::MatchResult::allow(
                        CategorySet::EMPTY,
                        Some(rule.id.clone()),
                    );
                }
                crate::matcher::RuleAction::Deny => {
                    return crate::matcher::MatchResult::deny(
                        rule.categories,
                        Some(rule.id.clone()),
                    );
                }
                crate::matcher::RuleAction::Log => {
                    // Log but continue checking
                }
                crate::matcher::RuleAction::Redirect => {
                    // Would redirect
                }
            }
        }

        // Then check category-based matcher
        self.matcher.match_domain(domain)
    }

    /// Get the policy version
    #[must_use]
    pub const fn version(&self) -> u64 {
        self.filter_policy.version
    }

    /// Get the policy epoch
    #[must_use]
    pub const fn epoch(&self) -> u64 {
        self.filter_policy.epoch
    }

    /// Get tenant ID
    #[must_use]
    pub fn tenant_id(&self) -> &str {
        &self.filter_policy.tenant_id
    }
}

/// Policy compiler for building matchers from domain lists
pub struct PolicyCompiler;

impl PolicyCompiler {
    /// Compile a filter policy into a tenant policy with matcher
    pub fn compile(policy: FilterPolicy, domain_lists: DomainLists) -> Result<TenantPolicy> {
        let matcher = Arc::new(DomainMatcher::new());

        // Add enabled category domains
        for category in policy.enabled_categories.iter() {
            if let Some(domains) = domain_lists.by_category.get(&category) {
                for domain in domains {
                    matcher.add_domain(domain, CategorySet::from(category), None)?;
                }
            }
        }

        // Add custom rules
        for rule in policy.custom_rules.enabled_rules() {
            matcher.add_domain(&rule.domain, rule.categories, Some(rule.id.clone()))?;
        }

        // Add denylist
        for domain in &domain_lists.denylist {
            matcher.add_domain(
                domain,
                CategorySet::from(Category::Malware),
                Some("denylist".to_string()),
            )?;
        }

        // Allowlist domains are handled by custom rules with Allow action

        Ok(TenantPolicy {
            filter_policy: policy,
            matcher,
            compiled_at: chrono::Utc::now(),
        })
    }
}

/// Policy registry for managing multiple tenant policies
#[derive(Debug, Default)]
pub struct PolicyRegistry {
    policies: dashmap::DashMap<String, Arc<TenantPolicy>>,
}

impl PolicyRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or update a tenant policy
    pub fn set_policy(&self, policy: Arc<TenantPolicy>) {
        self.policies.insert(policy.tenant_id().to_string(), policy);
    }

    /// Get a tenant policy
    #[must_use]
    pub fn get_policy(&self, tenant_id: &str) -> Option<Arc<TenantPolicy>> {
        self.policies.get(tenant_id).map(|v| v.clone())
    }

    /// Remove a tenant policy
    #[must_use]
    pub fn remove_policy(&self, tenant_id: &str) -> bool {
        self.policies.remove(tenant_id).is_some()
    }

    /// Get all tenant IDs
    #[must_use]
    pub fn tenant_ids(&self) -> Vec<String> {
        self.policies.iter().map(|e| e.key().clone()).collect()
    }

    /// Get policy count
    #[must_use]
    pub fn len(&self) -> usize {
        self.policies.len()
    }

    /// Check if empty
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.policies.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::{Category, CategorySet};

    #[test]
    fn test_filter_policy_default() {
        let policy = FilterPolicy::default();
        assert_eq!(policy.version, 1);
        assert_eq!(policy.epoch, 1);
        assert!(policy.safe_search_enabled);
    }

    #[test]
    fn test_blocked_response_serialization() {
        let resp = BlockedResponse::NxDomain;
        let json = serde_json::to_string(&resp).unwrap();
        assert_eq!(json, "\"nx_domain\"");

        let resp: BlockedResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, BlockedResponse::NxDomain);
    }

    #[test]
    fn test_domain_lists() {
        let mut lists = DomainLists::default();
        lists.by_category.insert(
            Category::Malware,
            vec!["bad1.com".to_string(), "bad2.com".to_string()],
        );
        lists.allowlist.push("good.com".to_string());
        lists.denylist.push("evil.com".to_string());

        assert_eq!(lists.by_category.get(&Category::Malware).unwrap().len(), 2);
        assert_eq!(lists.allowlist.len(), 1);
        assert_eq!(lists.denylist.len(), 1);
    }

    #[test]
    fn test_policy_registry() {
        let registry = PolicyRegistry::new();
        assert!(registry.is_empty());

        // Would need a real TenantPolicy to test fully
        // registry.set_policy(...);
    }
}
