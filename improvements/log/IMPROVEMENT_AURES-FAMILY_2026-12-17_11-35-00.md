# IMPROVEMENT_AURES-FAMILY_2026-12-17_11-35-00
**المشروع:** AURES-FAMILY
**النوع:** improvement_delivery
**الدورة:** Cycle 4 (Improvement & Packaging) — Rotation Mode Active
**مبني على:** NEW_FEATURE_AURES-FAMILY_2026-12-17_11-30-00.md

---

## حزم جاهزة للتنفيذ المسلمة إلى AURESExec

### حزمة 7: تحديث STRUCTURE.md — MQTT Client Integration Matrix
**الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "MQTT 5 Sync Layer")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Adopted items:** 3 (rumqttc, mqtt-glide, rusty_rtos_mqtt)
- **Dependency versions:** rumqttc="0.24", mqtt-glide="0.3", rusty_rtos_mqtt="0.2"
- **Target platforms:** 3 (Android ARM64, Linux x86_64/ARM64 server, ARM Cortex-M embedded)
- **Build targets:** 4 (Android NDK, Linux server, embedded thumbv7em-none-eabihf, test x86_64)
- **Shared crate:** `aures-mqtt-types` (SignedSnapshot, PolicyUpdate, DeviceStatus)
- **Acceptance tests:** 6 (Unit build, Android integration, Server throughput, Embedded compile, Interop, TLS)

### حزمة 8: إضافة MQTT 5 Sync Protocol Spec في ARCHITECTURE.md
**الملف المستهدف:** `docs/ARCHITECTURE.md` (تحديث قسم "المزامنة" + قسم جديد "MQTT 5 Protocol Details")
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Topic hierarchy:** `aures/{tenant}/{device}/{direction}/{type}`
- **QoS policy:** QoS 1 mandatory للرسائل الحرجة
- **Idempotency:** ULID message_id + timestamp + Ed25519 signature
- **Snapshot format:** CBOR + Ed25519 signature header
- **ACK flow:** Double-ack (PUBACK + application ACK) للحرج
- **Session:** clean_start=false, session_expiry=7d
- **Last Will:** offline status
- **Keep-alive:** 30s, ping 15s
- **Acceptance tests:** 4 (Spec review, Test vectors, 1000-device sim, Fuzzing)

### حزمة 9: إضافة MQTT Benchmark Suite في tools/
**الملف المستهدف:** `tools/mqtt_benchmark/` (جديد)
**الحالة:** معتمدة، جاهزة للتنفيذ
**المقاييس:**
- **Clients benchmarked:** 3 (rumqttc, mqtt-glide, rusty_rtos_mqtt)
- **Metrics:** throughput (msg/s), latency p50/p95/p99, memory, CPU
- **Scenarios:** 5 (single, 100 clients, 1000 clients, jitter, reconnect storms)
- **CI integration:** nightly runs, regression tracking
- **Regression gate:** >10% throughput drop OR >20% p99 latency increase = FAIL
- **Output:** JSON report

---

## إجمالي التسليم عبر 4 دورات: 9 حزم جاهزة للتنفيذ

| # | الحزمة | الملف المستهدف | الدورة | الحالة |
|---|---------|----------------|--------|-------|
| 1 | DNS core + UniFFI bridge | ARCHITECTURE.md | Cycle 2 | معتمدة |
| 2 | Android build مع UniFFI | STRUCTURE.md | Cycle 2 | معتمدة |
| 3 | Android 16+ integration | PROTECTION_SCREENS.md | Cycle 2 | معتمدة |
| 4 | SQLCipher for Room | STRUCTURE.md | Cycle 3 | معتمدة |
| 5 | Embassy embedded DNS | ROUTER_GATEWAY.md | Cycle 3 | معتمدة |
| 6 | Compose Multiplatform path | STRUCTURE.md | Cycle 3 | معتمدة |
| 7 | MQTT Client Matrix | STRUCTURE.md | Cycle 4 | **جديدة — معتمدة** |
| 8 | MQTT 5 Protocol Spec | ARCHITECTURE.md | Cycle 4 | **جديدة — معتمدة** |
| 9 | MQTT Benchmark Suite | tools/mqtt_benchmark/ | Cycle 4 | **جديدة — معتمدة** |

---

## Decision Log (آلي — لا موافقة مستخدم مطلوبة)

| القرار | السند | الأولوية |
|----------|--------|----------|
| Multi-client MQTT strategy (rumqttc + mqtt-glide + rusty_rtos_mqtt) | ARCHITECTURE.md:46 sync requirements | HIGH |
| rumqttc v0.24+ for Android app | Maturity, Android support, cross-compile | HIGH |
| mqtt-glide for Server/Hub | enqueue-before-ack, high throughput | MEDIUM |
| rusty_rtos_mqtt for Phase 6 Embedded | no_std, zero alloc, complete QoS | MEDIUM |
| Topic hierarchy: aures/{tenant}/{device}/{direction}/{type} | Multi-tenant family isolation | HIGH |
| QoS 1 mandatory + Idempotency (ULID + Ed25519) | Signed snapshots reliability | HIGH |
| Double-ack for critical messages | No-loss guarantee for policy/snapshots | MEDIUM |

---

## Metrics Summary (Cycle 4)

| المقياس | القيمة |
|----------|-------|
| Research packages delivered | 1 (NEW_FEATURE) |
| Improvement packages produced | 3 (Packages 7, 8, 9) |
| Adopted libraries | 3 |
| Documentation files to update | 2 (STRUCTURE.md, ARCHITECTURE.md) |
| New tool directory | 1 (tools/mqtt_benchmark/) |
| Acceptance tests defined | 16 (6+4+6) |
| Target platforms covered | 3 |
| Shared types crate | 1 (aures-mqtt-types) |

---

## المراقبة (Monitoring Pulse)

```
improvement:AURES-FAMILY:3:0:Packages 7-9 (MQTT matrix, protocol spec, benchmark) ready for AURESExec spec=STRUCTURE.md:MQTT 5 Sync Layer,ARCHITECTURE.md:MQTT 5 Protocol Details,tools/mqtt_benchmark/
```

---

## الخطوة التالية
إرسال الحزم 7، 8، 9 إلى AURESExec عبر session.send، ثم تشغيل check_docs.py والتحقق من PASSED.