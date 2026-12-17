# IMPROVEMENT_AURES-FAMILY_2026-12-17_12-05-00
**المشروع:** AURES-FAMILY
**النوع:** improvement_delivery
**الدورة:** Cycle 5 (Improvement & Packaging) — Rotation Mode Active
**مبني على:** NEW_FEATURE_AURES-FAMILY_2026-12-17_12-00-00.md

---

## حزم جاهزة للتنفيذ المسلمة إلى AURESExec

### حزمة 10: إضافة `aures-mqtt-types` Crate في STRUCTURE.md
**الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "`aures-mqtt-types` Shared Types Crate Implementation")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Adopted items:** 1 crate جديد (`aures-mqtt-types`)
- **Dependencies:** serde, cbor4ii, ed25519-dalek, ulid, thiserror
- **Feature flags:** `std` (default)، `no_std` (embedded)
- **Types defined:** 6 (SignedSnapshot, PolicyUpdate, DeviceStatus, MessageId, ApplicationAck, MqttError)
- **Target platforms:** 3 (std, no_std, test)
- **Acceptance tests:** 6 (build std, build no_std, CBOR test vectors, Ed25519 verify, ULID monotonicity, idempotency window)

### حزمة 11: إضافة Android MQTT Client Wrapper في STRUCTURE.md
**الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Android MQTT Client — rumqttc Wrapper مع UniFFI")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Client:** rumqttc 0.24+ مع v5, rustls, tokio features
- **UniFFI bindings:** 5 interfaces (MqttClient, MqttConfig, PublishOptions, SubscribeOptions, MqttError)
- **Wrapper methods:** 7 (connect, publish_snapshot, publish_ack, subscribe_policy, subscribe_commands, disconnect, get_session_state)
- **Session management:** persistent, clean_start=false, auto-reconnect exponential backoff
- **Idempotency:** automatic ULID + timestamp + Ed25519 signing
- **Double-ACK:** ApplicationAck auto-send على استلام snapshot/policy
- **Build targets:** 3 (arm64-v8a, armeabi-v7a, x86_64)
- **Acceptance tests:** 6 (NDK build, Mosquitto connect, snapshot publish, policy receive, idempotency, TLS 1.3)

### حزمة 12: إضافة Server/Hub MQTT Service في STRUCTURE.md
**الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Server/Hub MQTT Service — mqtt-glide Implementation")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Client:** mqtt-glide 0.3+ مع tokio, flume features
- **Architecture:** MqttHubService + EventLoop + CommandChannel (flume)
- **Session backend:** Redis/SQLite لـ persistence (clean_start=false, 7d expiry)
- **Enqueue-before-ack:** flume sink implementation
- **Multi-tenant routing:** topic parsing → tenant isolation
- **Deduplication:** sliding window 10k message_id per tenant
- **ACK tracking:** pending ACKs مع 30s timeout + retransmission
- **Metrics:** Prometheus (throughput, latency, errors, active sessions)
- **Acceptance tests:** 6 (service start, 10k msg/s, p99<50ms, session persist, tenant isolation, deduplication, metrics)

### حزمة 13: إضافة Embedded MQTT Client في STRUCTURE.md
**الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "Embedded MQTT Client — rusty_rtos_mqtt لـ Phase 6 Router/Gateway")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Client:** rusty_rtos_mqtt 0.2+ مع no_std, zero alloc, forbid(unsafe)
- **I/O:** Application-driven via NetworkInterface trait
- **QoS:** Complete 1/2 state machine
- **Reconnect:** exponential backoff مع jitter، manual TLS re-establishment
- **Topics:** static subscription list (no dynamic subscribe)
- **Last Will:** offline status publish
- **TLS:** esp-mbedtls أو rustls-no-std
- **Build target:** thumbv7em-none-eabihf (ARM Cortex-M)
- **Acceptance tests:** 6 (no_std build, binary size <100KB, RAM <32KB, QoS 1 works, reconnect works, Last Will works)

### حزمة 14: إكمال `tools/mqtt_benchmark/` — Benchmark Suite Runnable
**الملف المستهدف:** `tools/mqtt_benchmark/` (إكمال Package 9 من Cycle 4)
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Project structure:** Cargo project مع 6 source files + criterion benches
- **Clients benchmarked:** 3 (rumqttc, mqtt-glide, rusty_rtos_mqtt)
- **Scenarios:** 5 (single, 100 clients, 1000 clients, jitter, reconnect storms)
- **Metrics:** throughput (msg/s), latency p50/p95/p99, memory, CPU
- **Regression gate:** >10% throughput drop OR >20% p99 latency increase = FAIL
- **CI integration:** GitHub Actions (ubuntu-latest + self-hosted ARM)
- **Output:** JSON report مع baseline tracking
- **Acceptance tests:** 4 (runnable, baseline recorded, regression gate works, CI runs)

---

## إجمالي التسليم عبر 5 دورات: 14 حزمة جاهزة للتنفيذ

| # | الحزمة | الملف المستهدف | الدورة | الحالة |
|---|---------|----------------|--------|-------|
| 1 | DNS core + UniFFI bridge | ARCHITECTURE.md | Cycle 2 | معتمدة |
| 2 | Android build مع UniFFI | STRUCTURE.md | Cycle 2 | معتمدة |
| 3 | Android 16+ integration | PROTECTION_SCREENS.md | Cycle 2 | معتمدة |
| 4 | SQLCipher for Room | STRUCTURE.md | Cycle 3 | معتمدة |
| 5 | Embassy embedded DNS | ROUTER_GATEWAY.md | Cycle 3 | معتمدة |
| 6 | Compose Multiplatform path | STRUCTURE.md | Cycle 3 | معتمدة |
| 7 | MQTT Client Matrix | STRUCTURE.md | Cycle 4 | معتمدة |
| 8 | MQTT 5 Protocol Spec | ARCHITECTURE.md | Cycle 4 | معتمدة |
| 9 | MQTT Benchmark Suite | tools/mqtt_benchmark/ | Cycle 4 | معتمدة |
| 10 | aures-mqtt-types Crate | STRUCTURE.md | Cycle 5 | **جديدة — معتمدة** |
| 11 | Android MQTT Wrapper | STRUCTURE.md | Cycle 5 | **جديدة — معتمدة** |
| 12 | Server/Hub MQTT Service | STRUCTURE.md | Cycle 5 | **جديدة — معتمدة** |
| 13 | Embedded MQTT Client | STRUCTURE.md | Cycle 5 | **جديدة — معتمدة** |
| 14 | Benchmark Suite Complete | tools/mqtt_benchmark/ | Cycle 5 | **جديدة — معتمدة** |

---

## Decision Log (آلي — لا موافقة مستخدم مطلوبة)

| القرار | السند | الأولوية |
|----------|--------|----------|
| Phase 2 implementation in 5 sequential phases (2A-2E) | Acceptance tests من الحزم 7، 8، 9 تتطلب تكامل فعلي | CRITICAL |
| aures-mqtt-types crate مع std/no_std features | Shared types لـ 3 platforms (Android, Server, Embedded) | CRITICAL |
| Android wrapper عبر UniFFI | Architecture.md:46 + STRUCTURE.md UniFFI standard | HIGH |
| Server service مع mqtt-glide enqueue-before-ack | High-throughput requirement (101k msg/s) | HIGH |
| Embedded client مع rusty_rtos_mqtt no_std | Phase 6 Router/Gateway requirement | MEDIUM |
| Benchmark suite مع regression gate | CI quality gate requirement | MEDIUM |

---

## Metrics Summary (Cycle 5)

| المقياس | القيمة |
|----------|-------|
| Research packages delivered | 1 (NEW_FEATURE) |
| Improvement packages produced | 5 (Packages 10-14) |
| New crates to create | 4 (mqtt-types, mqtt-android, hub-server/mqtt, embedded-mqtt) |
| Documentation files to update | 1 (STRUCTURE.md — 4 new sections) |
| Tool directory to complete | 1 (tools/mqtt_benchmark/) |
| Acceptance tests defined | 28 (6+6+6+6+4) |
| Target platforms covered | 4 (Android NDK, Linux server, Embedded ARM, CI) |
| Feature flags defined | 4 (std, no_std, v5, enqueue-before-ack) |

---

## المراقبة (Monitoring Pulse)

```
improvement:AURES-FAMILY:5:0:Packages 10-14 (MQTT Phase 2: types, android, server, embedded, benchmark) ready for AURESExec spec=STRUCTURE.md:4 new sections,tools/mqtt_benchmark/
```

---

## الخطوة التالية
إرسال الحزم 10-14 إلى AURESExec عبر session.send، ثم تشغيل check_docs.py والتحقق من PASSED.