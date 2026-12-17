//! AURES DNS Core - Filtering engine with Trie/Hash matching, cache, and rules
//!
//! This crate implements the core DNS filtering logic for AURES-FAMILY.
//! It provides:
//! - Domain matching using reverse Trie + Hash + optional Bloom filter
//! - Allow/deny lists with category support (16 categories)
//! - Local rules with priority
//! - TTL-respecting cache
//! - Engine health checks

#![allow(
    clippy::cargo_common_metadata,
    clippy::multiple_crate_versions,
    clippy::missing_panics_doc,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::needless_pass_by_value,
    clippy::should_implement_trait,
    clippy::struct_excessive_bools,
    clippy::unused_self,
    clippy::trivially_copy_pass_by_ref,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::missing_fields_in_debug,
    clippy::no_effect_underscore_binding,
    clippy::or_fun_call,
    let_underscore_drop,
    clippy::significant_drop_tightening,
    clippy::manual_let_else,
    clippy::unnecessary_wraps
)]

pub mod cache;
pub mod categories;
pub mod engine;
pub mod error;
pub mod matcher;
pub mod policy;
pub mod rules;

pub use cache::{CacheEntry, CacheStats, DnsCache};
pub use categories::{Category, CategorySet, CATEGORY_NAMES};
pub use engine::{DnsEngine, EngineConfig, EngineHealth, EngineStats};
pub use error::{DnsError, Result};
pub use matcher::{DomainMatcher, MatchResult, MatchType, RuleAction};
pub use policy::{FilterPolicy, PolicySnapshot, TenantPolicy};
pub use rules::{LocalRule, RulePriority, RuleSet};

use std::sync::Arc;

/// Re-export commonly used types
pub type SharedEngine = Arc<DnsEngine>;
pub type SharedCache = Arc<DnsCache>;
pub type SharedMatcher = Arc<DomainMatcher>;
pub type SharedPolicy = Arc<FilterPolicy>;
