//! Local rules with priority for DNS filtering

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::categories::CategorySet;
use crate::error::{DnsError, Result};
use crate::RuleAction;

/// Priority of a rule (higher = more important)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum RulePriority {
    Low = 0,
    #[default]
    Normal = 100,
    High = 200,
    Critical = 300,
}

/// A local rule for DNS filtering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalRule {
    pub id: String,
    pub domain: String,
    pub action: RuleAction,
    pub categories: CategorySet,
    pub priority: RulePriority,
    pub enabled: bool,
    pub comment: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl LocalRule {
    /// Create a new allow rule
    #[must_use]
    pub fn allow(id: String, domain: String, categories: CategorySet) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            domain: domain.to_lowercase().trim_end_matches('.').to_string(),
            action: RuleAction::Allow,
            categories,
            priority: RulePriority::Normal,
            enabled: true,
            comment: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Create a new deny rule
    #[must_use]
    pub fn deny(id: String, domain: String, categories: CategorySet) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            domain: domain.to_lowercase().trim_end_matches('.').to_string(),
            action: RuleAction::Deny,
            categories,
            priority: RulePriority::High,
            enabled: true,
            comment: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Create a new log-only rule
    #[must_use]
    pub fn log(id: String, domain: String, categories: CategorySet) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            domain: domain.to_lowercase().trim_end_matches('.').to_string(),
            action: RuleAction::Log,
            categories,
            priority: RulePriority::Normal,
            enabled: true,
            comment: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Check if rule matches a domain (exact or subdomain)
    #[must_use]
    pub fn matches(&self, domain: &str) -> bool {
        let domain_lower = domain.to_lowercase();
        let domain = domain_lower.trim_end_matches('.');
        let rule_domain = &self.domain;

        domain == rule_domain || domain.ends_with(&format!(".{rule_domain}"))
    }

    /// Get the effective action for a domain
    #[must_use]
    pub fn effective_action(&self, domain: &str) -> Option<RuleAction> {
        if self.enabled && self.matches(domain) {
            Some(self.action)
        } else {
            None
        }
    }
}

/// A set of local rules with priority-based resolution
#[derive(Debug, Default, Clone)]
pub struct RuleSet {
    rules: HashMap<String, LocalRule>,
    by_priority: Vec<String>, // Rule IDs sorted by priority (highest first)
}

impl RuleSet {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a rule
    pub fn add_rule(&mut self, rule: LocalRule) -> Result<()> {
        if rule.domain.is_empty() {
            return Err(DnsError::invalid_input("Rule domain cannot be empty"));
        }
        if rule.id.is_empty() {
            return Err(DnsError::invalid_input("Rule ID cannot be empty"));
        }
        if self.rules.contains_key(&rule.id) {
            return Err(DnsError::invalid_input(format!(
                "Rule with ID '{}' already exists",
                rule.id
            )));
        }

        let _priority = rule.priority;
        let id = rule.id.clone();

        self.rules.insert(id, rule);
        self.rebuild_priority_index();
        Ok(())
    }

    /// Remove a rule by ID
    pub fn remove_rule(&mut self, id: &str) -> bool {
        let removed = self.rules.remove(id).is_some();
        if removed {
            self.rebuild_priority_index();
        }
        removed
    }

    /// Get a rule by ID
    #[must_use]
    pub fn get_rule(&self, id: &str) -> Option<&LocalRule> {
        self.rules.get(id)
    }

    /// Get mutable rule by ID
    pub fn get_rule_mut(&mut self, id: &str) -> Option<&mut LocalRule> {
        self.rules.get_mut(id)
    }

    /// Update a rule
    pub fn update_rule(&mut self, id: &str, mut rule: LocalRule) -> Result<()> {
        if !self.rules.contains_key(id) {
            return Err(DnsError::not_found(format!("Rule '{id}' not found")));
        }
        rule.id = id.to_string();
        rule.updated_at = chrono::Utc::now();
        self.rules.insert(id.to_string(), rule);
        self.rebuild_priority_index();
        Ok(())
    }

    /// Enable/disable a rule
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        if let Some(rule) = self.rules.get_mut(id) {
            rule.enabled = enabled;
            rule.updated_at = chrono::Utc::now();
            true
        } else {
            false
        }
    }

    /// Resolve action for a domain (highest priority matching rule wins)
    #[must_use]
    pub fn resolve(&self, domain: &str) -> Option<(RuleAction, &LocalRule)> {
        for rule_id in &self.by_priority {
            if let Some(rule) = self.rules.get(rule_id) {
                if let Some(action) = rule.effective_action(domain) {
                    return Some((action, rule));
                }
            }
        }
        None
    }

    /// Get all rules sorted by priority (highest first)
    #[must_use]
    pub fn rules_by_priority(&self) -> Vec<&LocalRule> {
        self.by_priority
            .iter()
            .filter_map(|id| self.rules.get(id))
            .collect()
    }

    /// Get all enabled rules
    #[must_use]
    pub fn enabled_rules(&self) -> Vec<&LocalRule> {
        self.rules.values().filter(|r| r.enabled).collect()
    }

    /// Get rule count
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Check if empty
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Clear all rules
    pub fn clear(&mut self) {
        self.rules.clear();
        self.by_priority.clear();
    }

    /// Rebuild priority index
    fn rebuild_priority_index(&mut self) {
        let mut ids: Vec<_> = self.rules.keys().cloned().collect();
        ids.sort_by(|a, b| {
            let pa = self.rules[a].priority;
            let pb = self.rules[b].priority;
            pb.cmp(&pa) // Highest priority first
        });
        self.by_priority = ids;
    }

    /// Export rules for serialization
    #[must_use]
    pub fn export(&self) -> Vec<LocalRule> {
        self.rules.values().cloned().collect()
    }

    /// Import rules from serialization
    pub fn import(&mut self, rules: Vec<LocalRule>) -> Result<()> {
        self.clear();
        for rule in rules {
            self.add_rule(rule)?;
        }
        Ok(())
    }
}

impl Serialize for RuleSet {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.export().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for RuleSet {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let rules = Vec::<LocalRule>::deserialize(deserializer)?;
        let mut set = Self::new();
        set.import(rules).map_err(serde::de::Error::custom)?;
        Ok(set)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::categories::{Category, CategorySet};

    #[test]
    fn test_rule_creation() {
        let rule = LocalRule::allow(
            "r1".to_string(),
            "example.com".to_string(),
            CategorySet::from(Category::Ads),
        );
        assert_eq!(rule.action, RuleAction::Allow);
        assert!(rule.enabled);
    }

    #[test]
    fn test_rule_matching() {
        let rule = LocalRule::deny(
            "r1".to_string(),
            "bad.com".to_string(),
            CategorySet::from(Category::Malware),
        );
        assert!(rule.matches("bad.com"));
        assert!(rule.matches("sub.bad.com"));
        assert!(rule.matches("deep.sub.bad.com"));
        assert!(!rule.matches("good.com"));
        assert!(!rule.matches("bad.com.evil.com"));
    }

    #[test]
    fn test_priority_resolution() {
        let mut set = RuleSet::new();

        // Low priority allow
        set.add_rule(LocalRule::allow(
            "allow1".to_string(),
            "example.com".to_string(),
            CategorySet::EMPTY,
        ))
        .unwrap();

        // High priority deny
        let mut deny_rule = LocalRule::deny(
            "deny1".to_string(),
            "example.com".to_string(),
            CategorySet::from(Category::Malware),
        );
        deny_rule.priority = RulePriority::High;
        set.add_rule(deny_rule).unwrap();

        // Critical priority allow (should win)
        let mut allow_critical = LocalRule::allow(
            "allow_critical".to_string(),
            "example.com".to_string(),
            CategorySet::EMPTY,
        );
        allow_critical.priority = RulePriority::Critical;
        set.add_rule(allow_critical).unwrap();

        let (action, rule) = set.resolve("example.com").unwrap();
        assert_eq!(action, RuleAction::Allow);
        assert_eq!(rule.id, "allow_critical");
    }

    #[test]
    fn test_disabled_rule() {
        let mut set = RuleSet::new();
        let mut rule = LocalRule::deny(
            "deny1".to_string(),
            "bad.com".to_string(),
            CategorySet::from(Category::Malware),
        );
        rule.priority = RulePriority::Critical;
        set.add_rule(rule).unwrap();

        // Rule is enabled by default
        assert!(set.resolve("bad.com").is_some());

        // Disable it
        set.set_enabled("deny1", false);
        assert!(set.resolve("bad.com").is_none());
    }

    #[test]
    fn test_rule_update() {
        let mut set = RuleSet::new();
        set.add_rule(LocalRule::allow(
            "r1".to_string(),
            "example.com".to_string(),
            CategorySet::EMPTY,
        ))
        .unwrap();

        let mut updated = LocalRule::deny(
            "r1".to_string(),
            "example.com".to_string(),
            CategorySet::from(Category::Malware),
        );
        updated.priority = RulePriority::High;
        set.update_rule("r1", updated).unwrap();

        let (action, _) = set.resolve("example.com").unwrap();
        assert_eq!(action, RuleAction::Deny);
    }

    #[test]
    fn test_serialization() {
        let mut set = RuleSet::new();
        set.add_rule(LocalRule::allow(
            "r1".to_string(),
            "a.com".to_string(),
            CategorySet::EMPTY,
        ))
        .unwrap();
        set.add_rule(LocalRule::deny(
            "r2".to_string(),
            "b.com".to_string(),
            CategorySet::from(Category::Malware),
        ))
        .unwrap();

        let json = serde_json::to_string(&set).unwrap();
        let set2: RuleSet = serde_json::from_str(&json).unwrap();

        assert_eq!(set2.len(), 2);
        assert!(set2.resolve("a.com").is_some());
        assert!(set2.resolve("b.com").is_some());
    }
}
