//! AURES FFI Bridge - JNI/UniFFI bindings for Android
//!
//! This crate provides the FFI interface for the AURES DNS engine
//! to be used from Android (Kotlin) via JNI/UniFFI.

use aures_dns_core::{
    cache::DnsCache,
    engine::{DnsEngine, EngineConfig, EngineHealth, EngineStats},
    error::{DnsError, Result},
    matcher::DomainMatcher,
    policy::{
        DomainLists, FilterPolicy, PolicyCompiler, PolicyRegistry, PolicySnapshot, TenantPolicy,
    },
};
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jbyteArray, jlong, jstring};
use jni::JNIEnv;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};

uniffi::setup_scaffolding!();

/// FFI-safe EngineConfig
#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct FfiEngineConfig {
    pub cache_size: i32,
    pub cache_default_ttl_seconds: i32,
    pub cache_max_ttl_seconds: i32,
    pub cache_min_ttl_seconds: i32,
    pub matcher_bloom_capacity: i32,
    pub matcher_bloom_fpp: f64,
    pub max_concurrent_queries: i32,
    pub query_timeout_seconds: i32,
    pub enable_dnssec: bool,
    pub upstream_servers: Vec<String>,
}

impl From<FfiEngineConfig> for EngineConfig {
    fn from(config: FfiEngineConfig) -> Self {
        Self {
            cache_size: config.cache_size as usize,
            cache_default_ttl: Duration::from_secs(config.cache_default_ttl_seconds as u64),
            cache_max_ttl: Duration::from_secs(config.cache_max_ttl_seconds as u64),
            cache_min_ttl: Duration::from_secs(config.cache_min_ttl_seconds as u64),
            matcher_bloom_capacity: config.matcher_bloom_capacity as usize,
            matcher_bloom_fpp: config.matcher_bloom_fpp,
            max_concurrent_queries: config.max_concurrent_queries as usize,
            query_timeout: Duration::from_secs(config.query_timeout_seconds as u64),
            enable_dnssec: config.enable_dnssec,
            upstream_servers: config.upstream_servers,
        }
    }
}

/// FFI-safe EngineStats
#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct FfiEngineStats {
    pub queries_total: i64,
    pub queries_allowed: i64,
    pub queries_blocked: i64,
    pub queries_logged: i64,
    pub queries_redirected: i64,
    pub cache_hits: i64,
    pub cache_misses: i64,
    pub cache_hit_rate: f64,
    pub upstream_queries: i64,
    pub upstream_errors: i64,
    pub avg_latency_ms: f64,
    pub active_tenants: i32,
    pub cache_stats: FfiCacheStats,
}

impl From<EngineStats> for FfiEngineStats {
    fn from(stats: EngineStats) -> Self {
        Self {
            queries_total: stats.queries_total as i64,
            queries_allowed: stats.queries_allowed as i64,
            queries_blocked: stats.queries_blocked as i64,
            queries_logged: stats.queries_logged as i64,
            queries_redirected: stats.queries_redirected as i64,
            cache_hits: stats.cache_hits as i64,
            cache_misses: stats.cache_misses as i64,
            cache_hit_rate: stats.cache_hit_rate,
            upstream_queries: stats.upstream_queries as i64,
            upstream_errors: stats.upstream_errors as i64,
            avg_latency_ms: stats.avg_latency_ms,
            active_tenants: stats.active_tenants as i32,
            cache_stats: stats.cache_stats.into(),
        }
    }
}

/// FFI-safe CacheStats
#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct FfiCacheStats {
    pub entries: i32,
    pub hits: i64,
    pub misses: i64,
    pub evictions: i64,
    pub expired_removed: i64,
    pub memory_bytes: i64,
    pub hit_rate: f64,
}

impl From<aures_dns_core::cache::CacheStats> for FfiCacheStats {
    fn from(stats: aures_dns_core::cache::CacheStats) -> Self {
        Self {
            entries: stats.entries as i32,
            hits: stats.hits as i64,
            misses: stats.misses as i64,
            evictions: stats.evictions as i64,
            expired_removed: stats.expired_removed as i64,
            memory_bytes: stats.memory_bytes as i64,
            hit_rate: stats.hit_rate,
        }
    }
}

/// FFI-safe EngineHealth
#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct FfiEngineHealth {
    pub healthy: bool,
    pub cache_healthy: bool,
    pub matcher_healthy: bool,
    pub upstream_healthy: bool,
    pub policy_registry_healthy: bool,
    pub last_check: i64,
    pub issues: Vec<String>,
}

impl From<EngineHealth> for FfiEngineHealth {
    fn from(health: EngineHealth) -> Self {
        Self {
            healthy: health.healthy,
            cache_healthy: health.cache_healthy,
            matcher_healthy: health.matcher_healthy,
            upstream_healthy: health.upstream_healthy,
            policy_registry_healthy: health.policy_registry_healthy,
            last_check: health.last_check.timestamp_millis(),
            issues: health.issues,
        }
    }
}

/// FFI wrapper for the DNS Engine
pub struct FfiDnsEngine {
    inner: Arc<DnsEngine>,
}

impl FfiDnsEngine {
    pub fn new(config: FfiEngineConfig) -> Result<Self> {
        let engine = DnsEngine::new(config.into());
        Ok(Self {
            inner: Arc::new(engine),
        })
    }

    pub async fn process_query(&self, query: Vec<u8>, tenant_id: String) -> Result<Vec<u8>> {
        // Parse DNS query message
        let query_msg = hickory_proto::op::Message::from_vec(&query)
            .map_err(|e| DnsError::protocol(format!("Failed to parse query: {}", e)))?;

        // Process through engine
        let response = self.inner.process_query(&query_msg, &tenant_id).await?;

        // Serialize response
        let mut buf = Vec::new();
        response
            .emit(&mut buf)
            .map_err(|e| DnsError::protocol(format!("Failed to serialize response: {}", e)))?;

        Ok(buf)
    }

    pub async fn get_stats(&self) -> FfiEngineStats {
        self.inner.stats().await.into()
    }

    pub fn get_health(&self) -> FfiEngineHealth {
        self.inner.health().into()
    }

    pub fn clear_cache(&self) {
        self.inner.clear_cache();
    }

    pub fn clean_cache(&self) -> i32 {
        self.inner.clean_cache() as i32
    }

    pub fn get_uptime(&self) -> i64 {
        self.inner.uptime().as_millis() as i64
    }

    pub fn policy_registry(&self) -> FfiPolicyRegistry {
        FfiPolicyRegistry {
            inner: self.inner.policy_registry(),
        }
    }
}

/// FFI wrapper for PolicyRegistry
pub struct FfiPolicyRegistry {
    inner: Arc<PolicyRegistry>,
}

impl FfiPolicyRegistry {
    pub fn set_tenant_policy(&self, snapshot: Vec<u8>) -> Result<()> {
        let snapshot: PolicySnapshot = serde_json::from_slice(&snapshot)
            .map_err(|e| DnsError::policy(format!("Failed to parse policy snapshot: {}", e)))?;

        let tenant_policy = PolicyCompiler::compile(snapshot.filter_policy, snapshot.domain_lists)
            .map_err(|e| DnsError::policy(format!("Failed to compile policy: {}", e)))?;

        self.inner.set_policy(Arc::new(tenant_policy));
        Ok(())
    }

    pub fn remove_tenant_policy(&self, tenant_id: String) -> bool {
        self.inner.remove_policy(&tenant_id)
    }

    pub fn get_tenant_ids(&self) -> Vec<String> {
        self.inner.tenant_ids()
    }

    pub fn get_policy_count(&self) -> i32 {
        self.inner.len() as i32
    }
}

/// JNI bindings for direct Android integration
#[cfg(target_os = "android")]
mod jni_bindings {
    use super::*;
    use jni::objects::{JByteArray, JClass, JString};
    use jni::sys::{jbyteArray, jlong, jstring};
    use jni::JNIEnv;

    // Global engine instance (for JNI)
    static mut ENGINE_PTR: Option<*mut FfiDnsEngine> = None;

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeInit(
        mut env: JNIEnv,
        _class: JClass,
        config_json: JString,
    ) -> jlong {
        let config_str: String = env.get_string(&config_json).unwrap().into();
        let config: FfiEngineConfig = match serde_json::from_str(&config_str) {
            Ok(c) => c,
            Err(e) => {
                error!("Failed to parse config: {}", e);
                return 0;
            }
        };

        let engine = match FfiDnsEngine::new(config) {
            Ok(e) => e,
            Err(e) => {
                error!("Failed to create engine: {}", e);
                return 0;
            }
        };

        let boxed = Box::new(engine);
        let ptr = Box::into_raw(boxed);
        ENGINE_PTR = Some(ptr);
        ptr as jlong
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeProcessQuery(
        mut env: JNIEnv,
        _class: JClass,
        ptr: jlong,
        query: JByteArray,
        tenant_id: JString,
    ) -> jbyteArray {
        let engine = &*(ptr as *const FfiDnsEngine);
        let tenant_id: String = env.get_string(&tenant_id).unwrap().into();

        let query_bytes = env.convert_byte_array(&query).unwrap();

        // Create a runtime for async
        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(engine.process_query(query_bytes, tenant_id));

        match result {
            Ok(response) => env.byte_array_from_slice(&response).unwrap(),
            Err(e) => {
                error!("Query processing failed: {}", e);
                std::ptr::null_mut()
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeGetStats(
        mut env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) -> jstring {
        let engine = &*(ptr as *const FfiDnsEngine);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let stats = rt.block_on(engine.get_stats());
        let json = serde_json::to_string(&stats).unwrap();
        env.new_string(json).unwrap().into_raw()
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeGetHealth(
        mut env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) -> jstring {
        let engine = &*(ptr as *const FfiDnsEngine);
        let health = engine.get_health();
        let json = serde_json::to_string(&health).unwrap();
        env.new_string(json).unwrap().into_raw()
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeClearCache(
        _env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) {
        let engine = &*(ptr as *const FfiDnsEngine);
        engine.clear_cache();
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeCleanCache(
        _env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) -> i32 {
        let engine = &*(ptr as *const FfiDnsEngine);
        engine.clean_cache()
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeGetUptime(
        _env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) -> i64 {
        let engine = &*(ptr as *const FfiDnsEngine);
        engine.get_uptime()
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeSetTenantPolicy(
        mut env: JNIEnv,
        _class: JClass,
        ptr: jlong,
        snapshot: JByteArray,
    ) {
        let engine = &*(ptr as *const FfiDnsEngine);
        let snapshot_bytes = env.convert_byte_array(&snapshot).unwrap();
        let _ = engine.policy_registry().set_tenant_policy(snapshot_bytes);
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeRemoveTenantPolicy(
        mut env: JNIEnv,
        _class: JClass,
        ptr: jlong,
        tenant_id: JString,
    ) -> bool {
        let engine = &*(ptr as *const FfiDnsEngine);
        let tenant_id: String = env.get_string(&tenant_id).unwrap().into();
        engine.policy_registry().remove_tenant_policy(tenant_id)
    }

    #[no_mangle]
    pub unsafe extern "system" fn Java_com_aures_dns_DnsEngine_nativeDestroy(
        _env: JNIEnv,
        _class: JClass,
        ptr: jlong,
    ) {
        let _ = Box::from_raw(ptr as *mut FfiDnsEngine);
        ENGINE_PTR = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ffi_engine_creation() {
        let config = FfiEngineConfig {
            cache_size: 1000,
            cache_default_ttl_seconds: 300,
            cache_max_ttl_seconds: 86400,
            cache_min_ttl_seconds: 1,
            matcher_bloom_capacity: 10000,
            matcher_bloom_fpp: 0.01,
            max_concurrent_queries: 100,
            query_timeout_seconds: 5,
            enable_dnssec: false,
            upstream_servers: vec!["1.1.1.1:53".to_string()],
        };

        let engine = FfiDnsEngine::new(config).unwrap();
        let health = engine.get_health();
        assert!(health.healthy);
    }

    #[tokio::test]
    async fn test_ffi_stats() {
        let config = FfiEngineConfig {
            cache_size: 1000,
            cache_default_ttl_seconds: 300,
            cache_max_ttl_seconds: 86400,
            cache_min_ttl_seconds: 1,
            matcher_bloom_capacity: 10000,
            matcher_bloom_fpp: 0.01,
            max_concurrent_queries: 100,
            query_timeout_seconds: 5,
            enable_dnssec: false,
            upstream_servers: vec!["1.1.1.1:53".to_string()],
        };

        let engine = FfiDnsEngine::new(config).unwrap();
        let stats = engine.get_stats().await;
        assert_eq!(stats.queries_total, 0);
        assert_eq!(stats.active_tenants, 0);
    }

    #[tokio::test]
    async fn test_policy_registry() {
        let config = FfiEngineConfig {
            cache_size: 1000,
            cache_default_ttl_seconds: 300,
            cache_max_ttl_seconds: 86400,
            cache_min_ttl_seconds: 1,
            matcher_bloom_capacity: 10000,
            matcher_bloom_fpp: 0.01,
            max_concurrent_queries: 100,
            query_timeout_seconds: 5,
            enable_dnssec: false,
            upstream_servers: vec!["1.1.1.1:53".to_string()],
        };

        let engine = FfiDnsEngine::new(config).unwrap();
        let registry = engine.policy_registry();

        assert_eq!(registry.get_policy_count(), 0);
        assert!(registry.get_tenant_ids().is_empty());
    }
}
