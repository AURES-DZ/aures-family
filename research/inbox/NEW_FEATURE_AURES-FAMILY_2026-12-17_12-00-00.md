# NEW_FEATURE_AURES-FAMILY_2026-12-17_12-00-00
**المشروع:** AURES-FAMILY
**النوع:** research_discovery
**الدورة:** Cycle 5 (Research & Discovery) — Rotation Mode Active
**أولوية:** MQTT Phase 2 Implementation — Standards per documented acceptance criteria

---

## 1. MQTT Phase 2 Implementation — بناء الطبقة الفعلية للمزامنة
**المصدر:** ARCHITECTURE.md:46 (MQTT 5 sync requirement)، STRUCTURE.md:441-528 (MQTT 5 Sync Layer matrix)، NEW_FEATURE Cycle 4 (Package 7, 8, 9)
**ما يحل:** تنفيذ فعلي لحزم Cycle 4 المعتمدة — `aures-mqtt-types` shared crate + three client implementations + integration points مع DNS core و UniFFI bridge

### تحليل الفجوة: ما بين المواصفة والتنفيذ

| المكون | موثق في Cycle 4 | مفقود للتنفيذ |
|----------|------------------|--------------|
| **Shared Types** | `aures-mqtt-types` structure (STRUCTURE.md:481-494) | **Crate كامل مع CBOR + Ed25519 + ULID + serde** |
| **Android Client (rumqttc)** | Dependency + features (STRUCTURE.md:458-461) | **Wrapper crate مع UniFFI bindings + VpnService integration** |
| **Server/Hub (mqtt-glide)** | Dependency + features (STRUCTURE.md:463-467) | **Hub service مع session management + persistence + enqueue-before-ack** |
| **Embedded (rusty_rtos_mqtt)** | Dependency + features (STRUCTURE.md:469-474) | **no_std implementation مع manual I/O + reconnect logic** |
| **Benchmark Suite** | `tools/mqtt_benchmark/` structure (Package 9) | **Runnable Cargo project مع scenarios + CI regression gate** |

---

## 2. قرار آلي: اعتماد خطة تنفيذ Phase 2 مرحل

**القرار:** **تبنّى خطة 4 مراحل متتالية** — كل مرحلة تسلم artifact قابل للاختبار:

| المرحلة | التسليم | الملفات المستهدفة | معايير القبول (من الحزم 7، 8، 9) |
|---------|----------|------------------|----------------------------------|
| **Phase 2A** | `aures-mqtt-types` crate | `rust-core/mqtt-types/` | Unit build ✅، Test vectors CBOR/Ed25519 ✅ |
| **Phase 2B** | Android MQTT Client | `rust-core/mqtt-android/` + FFI bindings | Android integration test ✅ (Acceptance 2) |
| **Phase 2C** | Server/Hub MQTT Service | `rust-core/hub-server/mqtt/` | 10k msg/s throughput ✅ (Acceptance 3) |
| **Phase 2D** | Embedded MQTT Client | `rust-core/embedded-mqtt/` | `thumbv7em-none-eabihf` compile ✅ (Acceptance 4) |
| **Phase 2E** | Interop + TLS Verification | جميع المكونات + CI | Cross-client interop ✅ (Acceptance 5)، TLS 1.3 ✅ (Acceptance 6) |

**السند:** Acceptance tests من الحزم 7، 8، 9 تتطلب تكامل فعلي — لا مواصفات فقط.

---

## 3. حزم جاهزة للتنفيذ لـ AURESExec (دورة 5)

### حزمة 10: إضافة `aures-mqtt-types` Crate في STRUCTURE.md
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد بعد MQTT 5 Sync Layer: "`aures-mqtt-types` Shared Types Crate Implementation")
- **التغييرات:**
  - Crate structure كامل مع paths
  - Dependencies: `serde` (with `derive`), `cbor4ii` (CBOR)، `ed25519-dalek` (Ed25519)، `ulid` (ULID)، `thiserror` (error types)
  - Types: `SignedSnapshot`, `PolicyUpdate`, `DeviceStatus`, `MessageId`, `ApplicationAck`, `MqttError`
  - Serialization: CBOR with deterministic encoding، Ed25519 signature verification
  - Unit tests: test vectors لـ CBOR encoding/decoding، signature verification، idempotency checks
  - Feature flags: `std` (default)، `no_std` (للـ embedded)
- **معايير القبول (Acceptance Tests):**
  1. `cargo build --all-targets --features std` ينجح
  2. `cargo build --all-targets --features no_std` ينجح للـ embedded
  3. Test vectors: CBOR snapshot encoding/decoding يطابق spec في ARCHITECTURE.md:108-123
  4. Ed25519 signature verification passes مع known test vectors
  5. ULID generation monotonicity test
  6. Idempotency sliding window (10k IDs) test

### حزمة 11: إضافة Android MQTT Client Wrapper في STRUCTURE.md
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Android MQTT Client — rumqttc Wrapper مع UniFFI")
- **التغييرات:**
  - Crate: `rust-core/mqtt-android/` مع dependency على `rumqttc` + `aures-mqtt-types`
  - UniFFI bindings: UDL definitions لـ `MqttClient`, `MqttConfig`, `PublishOptions`, `SubscribeOptions`
  - Wrapper methods: `connect()`, `publish_snapshot()`, `publish_ack()`, `subscribe_policy()`, `subscribe_commands()`, `disconnect()`
  - Session management: persistent session مع `clean_start=false`، auto-reconnect مع exponential backoff
  - Idempotency integration: automatic `MessageId` generation (ULID) + timestamp + Ed25519 signing
  - Double-ACK flow: تطبيق ApplicationAck عند استلام snapshot/policy
  - TLS: rustls مع certificate pinning support
  - Android integration: `cargo ndk` build، JNILibs copy، Kotlin bindings generation
- **معايير القبول (من حزمة 7 Acceptance 2):**
  1. `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release` ينجح
  2. Android client يتصل بـ local Mosquitto MQTT 5 broker
  3. ينشر `SignedSnapshot` QoS 1 مع signed payload — يستلم PUBACK
  4. يستقبل `PolicyUpdate` QoS 1 — يرسل ApplicationAck تلقائياً
  5. Idempotency: إعادة إرسال نفس `message_id` لا تكرر المعالجة
  6. TLS 1.3 connection مع rustls تنجح

### حزمة 12: إضافة Server/Hub MQTT Service في STRUCTURE.md
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Server/Hub MQTT Service — mqtt-glide Implementation")
- **التغييرات:**
  - Crate: `rust-core/hub-server/mqtt/` مع dependency على `mqtt-glide` + `aures-mqtt-types` + `flume`
  - Service architecture: `MqttHubService` مع `EventLoop` + `CommandChannel` (flume)
  - Session persistence: Redis/SQLite backend لـ session state (clean_start=false, 7d expiry)
  - Enqueue-before-ack: implementation مع `flume` sink — PUBACK فقط بعد acceptance في application sink
  - Multi-tenant routing: topic parsing `aures/{tenant}/{device}/...` → tenant isolation
  - Message deduplication: sliding window 10k `message_id` per tenant
  - Application ACK tracking: pending ACKs مع timeout 30s + retransmission
  - Metrics: Prometheus metrics (throughput، latency، errors، active sessions)
  - Graceful shutdown: drain في-flight messages، persist sessions
- **معايير القبول (من حزمة 7 Acceptance 3):**
  1. Service يبدأ ويستقبل connections من 3 clients (Android, embedded, test)
  2. Handles 10,000 msg/sec QoS 1 مع enqueue-before-ack verification
  2. Latency p99 < 50ms تحت الحمل
  3. Session persistence: restart service → sessions restored
  4. Multi-tenant isolation: tenant A لا يرى رسائل tenant B
  5. Deduplication: duplicate `message_id` rejected
  6. Metrics endpoint يعرض throughput/latency/errors

### حزمة 13: إضافة Embedded MQTT Client في STRUCTURE.md
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Embedded MQTT Client — rusty_rtos_mqtt لـ Phase 6 Router/Gateway")
- **التغييرات:**
  - Crate: `rust-core/embedded-mqtt/` مع `rusty_rtos_mqtt` + `aures-mqtt-types` (no_std)
  - `no_std` + `zero alloc` + `forbid(unsafe)` configuration
  - Manual record arrays management (per rusty_rtos_mqtt requirements)
  - Application-driven I/O: `NetworkInterface` trait للـ ESP32/STM32/RP2040 HAL
  - Complete QoS 1/2 state machine (per spec)
  - Reconnect logic: exponential backoff مع jitter، manual TCP/TLS re-establishment
  - Topic subscription management: static topic list (no dynamic subscribe في embedded)
  - Last Will configuration: offline status publish
  - TLS integration: `esp-mbedtls` أو `rustls-no-std` حسب target
- **معايير القبول (من حزمة 7 Acceptance 4):**
  1. `cargo build --release --target thumbv7em-none-eabihf --features no_std` ينجح
  2. Binary size < 100KB (code + data)
  3. RAM usage < 32KB للـ MQTT state
  4. QoS 1 publish/ack مع broker يعمل
  5. Reconnect بعد network interruption يعمل
  6. Last Will publish عند ungraceful disconnect

### حزمة 14: إكمال `tools/mqtt_benchmark/` — Benchmark Suite Runnable
- **الملف المستهدف:** `tools/mqtt_benchmark/` (جديد — إكمال Package 9)
- **التغييرات:**
  - Cargo project structure:
    ```
    tools/mqtt_benchmark/
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs              # CLI entry، scenario runner
    │   ├── clients.rs           # Client implementations (rumqttc, mqtt-glide, rusty_rtos_mqtt)
    │   ├── scenarios.rs         # 5 scenarios: single, 100, 1000, jitter, reconnect
    │   ├── metrics.rs           # Metrics collection (throughput, latency p50/p95/p99, mem, CPU)
    │   ├── report.rs            # JSON output + regression detection
    │   └── broker.rs            # Test broker management (embedded Mosquitto)
    └── benches/
        └── benchmark.rs         # Criterion benchmarks
    ```
  - Scenario definitions:
    | السيناريو | العملاء | المدة | الوصف |
    |-----------|---------|------|-------|
    | single | 1 | 30s | Baseline throughput/latency |
    | 100 clients | 100 | 60s | Connection handling + message routing |
    | 1000 clients | 1000 | 120s | Stress test، session limits |
    | jitter | 50 | 60s | Network latency injection (tc netem) |
    | reconnect storms | 200 | 60s | Mass disconnect/reconnect |
  - Regression gate: CI يفشل إذا throughput انخفض >10% أو latency p99 زاد >20% مقابل baseline
  - Output: JSON report معجميع المقاييس لكل client + scenario
- **معايير القبول (من حزمة 9):**
  1. `cargo run --release` ينتج تقرير JSON كامل
  2. Baseline نتائج مسجلة للثلاثة عملاء
  3. Regression gate: CI يفشل عند >10% throughput drop OR >20% p99 latency increase
  4. Runs على GitHub Actions (ubuntu-latest + self-hosted ARM для embedded)

---

## 4. تكامل مع المعمارية الحالية

### نقاط التكامل المطلوبة

| نقطة التكامل | الملف/المكون | الوصف |
|--------------|--------------|-------|
| **DNS Core → MQTT** | `rust-core/dns-core/` | Child Agent يرسل DNS query logs عبر MQTT snapshots |
| **UniFFI Bridge → Android MQTT** | `rust-core/ffi-bridge/` | Expose `MqttClient` عبر UniFFI للـ Kotlin |
| **Hub Server → MQTT** | `rust-core/hub-server/` | `MqttHubService` كـ core service في Hub |
| **Embedded DNS → MQTT** | `rust-core/embedded-dns/` (Phase 6) | Router device syncs policies عبر embedded MQTT |
| **SQLCipher → MQTT** | `android/guardian/`, `android/child-agent/` | Persist session state، pending ACKs، message_id window |

### تحديث ARCHITECTURE.md المطلوب
- قسم "MQTT 5 Sync Protocol Specification" → إضافة "Implementation Status" subsection
- ربط كل مكون بمرحلة التنفيذ (2A–2E)

---

## ملخص الدورة
| ميزة | قرار | أولوية | تسليم للتنفيذ |
|------|--------|--------|----------------|
| `aures-mqtt-types` crate (Phase 2A) | **تبنّى** | CRITICAL | حزمة 10 |
| Android MQTT wrapper (Phase 2B) | **تبنّى** | HIGH | حزمة 11 |
| Server/Hub MQTT service (Phase 2C) | **تبنّى** | HIGH | حزمة 12 |
| Embedded MQTT client (Phase 2D) | **تبنّى** | MEDIUM (Phase 6) | حزمة 13 |
| Benchmark suite completion (Phase 2E) | **تبنّى** | MEDIUM | حزمة 14 |

**سطر المراقبة:**
```
research:AURES-FAMILY:5:4:MQTT Phase 2 implementation plan (5 packages: types, android, server, embedded, benchmark) adopted
```

---

## إجمالي الحزم عبر 5 دورات: **14 حزمة جاهزة للتنفيذ**
1. ARCHITECTURE.md — DNS core + UniFFI (Cycle 2)
2. STRUCTURE.md — Android build مع UniFFI (Cycle 2)
3. PROTECTION_SCREENS.md — Android 16+ integration (Cycle 2)
4. STRUCTURE.md — SQLCipher for Room (Cycle 3)
5. ROUTER_GATEWAY.md — Embassy embedded DNS (Cycle 3)
6. STRUCTURE.md — Compose Multiplatform path (Cycle 3)
7. STRUCTURE.md — MQTT Client Matrix (Cycle 4)
8. ARCHITECTURE.md — MQTT 5 Protocol Spec (Cycle 4)
9. tools/mqtt_benchmark/ — Benchmark Suite (Cycle 4)
10. STRUCTURE.md — `aures-mqtt-types` Crate (Cycle 5) ← **جديد**
11. STRUCTURE.md — Android MQTT Wrapper (Cycle 5) ← **جديد**
12. STRUCTURE.md — Server/Hub MQTT Service (Cycle 5) ← **جديد**
13. STRUCTURE.md — Embedded MQTT Client (Cycle 5) ← **جديد**
14. tools/mqtt_benchmark/ — Benchmark Suite Complete (Cycle 5) ← **جديد**