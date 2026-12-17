# NEW_FEATURE_AURES-FAMILY_2026-12-17_11-30-00
**المشروع:** AURES-FAMILY
**النوع:** research_discovery
**الدورة:** Cycle 4 (Research & Discovery) — Rotation Mode Active

---

## 1. MQTT 5 Client Selection for AURES — مقارنة شاملة
**المصدر:** docs.rs, GitHub (rumqttc, mqtt-glide, microsoft/rust-mqtt-client, rusty_rtos_mqtt), TestMQTT, ConnectMQ
**ما يحل:** اختيار عميل MQTT 5 Rust لـ Phase 2 Family MVP المزامنة — يتطلب MQTT 5 over TLS، QoS 1 + Idempotency، Signed Snapshots + ACK (ARCHITECTURE.md:46)

### المرشحون الرئيسيون

| المعيار | **rumqttc** | **mqtt-glide** | **microsoft/rust-mqtt-client** | **rusty_rtos_mqtt** | **paho-mqtt** |
|----------|-------------|----------------|--------------------------------|---------------------|---------------|
| **نوع التنفيذ** | Pure Rust، async Tokio | Pure Rust، async Tokio | Pure Rust، async Tokio | Pure Rust، no_std، zero alloc | C wrapper (paho C) |
| **MQTT 5** | ✅ (module `v5`) | ✅ (MQTT 5 only) | ✅ (MQTT 5 focused) | ✅ (complete MQTT 5) | ✅ (via create options) |
| **QoS 1** | ✅ كامل | ✅ enqueue-before-ack | ✅ كامل | ✅ كامل state machine | ✅ كامل |
| **QoS 2** | ❌ غير مكتمل | ❌ لا يدعم | ❌ API محفوظ فقط | ✅ كامل | ✅ كامل |
| **TLS** | ✅ rustls (default) | ✅ TCP/TLS | ✅ rustls | ✅ (يتطلب تكامل) | ✅ OpenSSL (C) |
| **Event Loop** | يجب polling يدوي | لا event loop (read/write tasks) | يجب polling يدوي | يجب polling يدوي | background threads |
| **Cross-compile** | ✅ سهل (no OpenSSL) | ✅ سهل | ✅ سهل | ✅ ممتاز (no_std) | ⚠️ يتطلب C toolchain |
| **Android/Native** | ✅ يعمل | ✅ يعمل | ✅ يعمل | ✅ مثالي للـ embedded | ⚠️ صعب على Android |
| **Performance (QoS 1 outbound pipelined)** | 86,440 msg/s | **101,179** msg/s | n/a | n/a | 61,848 msg/s |
| **Ingress QoS 1 after_enqueue** | 52,654 msg/s | **56,914** msg/s | n/a | n/a | n/a |
| **License** | MIT/Apache-2.0 | MIT/Apache-2.0 | MIT | MIT/Apache-2.0 | EPL/EDL |
| **Maturity** | الأكثر استخداماً | أحدث، high-throughput | Microsoft، correctness-focused | coreMQTT port، verified | ناضج جداً، C-based |

### تحليل معمق للثلاثة الأوائل

#### **rumqttc** — الخيار الافتراضي المعياري
- **الإيجابيات:** الأكثر استخداماً في Rust ecosystem، وثائق ممتازة، أمثلة وفيرة، TLS عبر rustls (لا OpenSSL)، يدعم MQTT 3.1.1 و 5، cross-compile ممتاز للـ ARM gateways
- **السلبيات:** يجب polling `EventLoop` يدوياً في task منفصل، backpressure عبر bounded channel قد يفاجئ
- **مناسب لـ:** Android app، server components، embedded gateway (مع polling task)

#### **mqtt-glide** — عالي الأداء، enqueue-before-ack
- **الإيجابيات:** أعلى throughput في benchmarks، **enqueue-before-ack** يضمن أن PUBACK يُرسل فقط بعد قبول الرسالة في sink التطبيق (ضمان تسليم أقوى)، لا event loop للـ polling (read/write tasks منفصلة)، keep-alive تحت الحمل، MQTT 5 only يبسط الكود
- **السلبيات:** أحدث (أقل نضج)، MQTT 5 only (لا 3.1.1)، لا QoS 2، لا WebSockets، لا no_std
- **مناسب لـ:** High-throughput server components، حيث ضمان التسليم حرج

#### **rusty_rtos_mqtt** — للـ embedded/router (Phase 6)
- **الإيجابيات:** **no_std، zero alloc، forbid(unsafe)**، كامل MQTT 5 state machine (QoS 1/2)، diffed ضد coreMQTT C، مثالي للأجهزة المدمجة (ESP32، STM32، RP2040)
- **السلبيات:** يتطلب manual record arrays management، لا reconnect تلقائي، application-driven I/O
- **مناسب لـ:** **Phase 6 Router/Gateway device** (Embedded DNS + MQTT sync)

---

## 2. قرار آلي: اعتماد استراتيجية متعددة العملاء

**القرار:** **تبنّى استراتيجية متعددة العملاء حسب المكون:**

| المكون | العميل المعتمد | السبب |
|---------|----------------|-------|
| **Android App (Phase 2)** | `rumqttc` v0.24+ (مع `v5` module) | ناضج، يعمل على Android، cross-compile سهل، أمثلة وفيرة |
| **Server/Hub (Phase 2/4)** | `mqtt-glide` (للـ high-throughput ingress) | enqueue-before-ack يضمن signed snapshots reliability، أداء أعلى |
| **Router/Gateway Embedded (Phase 6)** | `rusty_rtos_mqtt` v0.2+ | no_std، zero alloc، complete QoS state machine، verified ضد coreMQTT |
| **Testing/Integration** | `paho-mqtt` (كمرجع) | ناضج، MQTT 5 كامل، للمقارنة والتحقق |

**السند:** ARCHITECTURE.md:46 يتطلب "MQTT 5 over TLS (QoS 1 + Idempotency) + Signed Snapshots + ACK" — كل عميل أعلاه يدعم هذا، لكن لكل سياق تشغيلي متطلباته الخاصة.

---

## 3. حزم جاهزة للتنفيذ لـ AURESExec (دورة 4)

### حزمة 7: تحديث STRUCTURE.md — MQTT Client Integration Matrix
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم جديد: "MQTT 5 Sync Layer")
- **التغييرات:**
  - مصفوفة اختيار العميل لكل مكون (Android، Server، Embedded)
  - Dependency versions مختبرة: `rumqttc = "0.24"`، `mqtt-glide = "0.3"`، `rusty_rtos_mqtt = "0.2"`
  - Cargo features المقترحة: `rumqttc` مع `v5`، `rustls`، `tokio`؛ `mqtt-glide` مع `tokio`، `flume` sink
  - Build instructions لكل target (Android NDK، server Linux، embedded no_std)
  - Shared types: `SignedSnapshot`، `PolicyUpdate`، `DeviceStatus` — معرّفة في crate مشترك `aures-mqtt-types`
- **معايير القبول (Acceptance Tests):**
  1. **Unit:** Cargo build ينجح لجميع الثلاثة targets مع features المحددة
  2. **Integration:** `rumqttc` Android client يتصل بـ local Mosquitto MQTT 5 broker، ينشر/يستقبل QoS 1 مع signed snapshot
  3. **Integration:** `mqtt-glide` server handle يستقبل 10k msg/sec QoS 1 مع enqueue-before-ack verification
  4. **Embedded:** `rusty_rtos_mqtt` ي compile لـ `thumbv7em-none-eabihf` (ARM Cortex-M) مع no_std
  5. **Interop:** جميع الثلاثة يتبادلون رسائل MQTT 5 QoS 1 مع نفس broker بنجاح
  6. **TLS:** جميع الثلاثة يتصلون عبر TLS 1.3 مع rustls (أو المقدم المناسب) بنجاح

### حزمة 8: إضافة MQTT 5 Sync Protocol Spec في ARCHITECTURE.md
- **الملف المستهدف:** `docs/ARCHITECTURE.md` (تحديث قسم "المزامنة" + قسم جديد "MQTT 5 Protocol Details")
- **التغييرات:**
  - Topic hierarchy: `aures/{tenant}/{device}/{direction}/{type}` (مثال: `aures/family-123/device-abc/up/snapshot`)
  - QoS 1 mandatory لجميع الرسائل الحرجة (snapshots، policy updates، acks)
  - Idempotency: كل رسالة تحمل `message_id` (ULID) + `timestamp` + `signature` (Ed25519)
  - Signed Snapshot format: CBOR-encoded مع Ed25519 signature في header
  - ACK flow: Publisher ينتظر PUBACK، ثم ينتظر application-level ACK من المستلم (double-ack للحرج)
  - Reconnect/resubscribe logic: clean_start=false، session expiry=7 days، manual resubscribe على ConnAck
  - Last Will: كل device يرسل `offline` status عند انقطاع غير متوقع
  - Keep-alive: 30 seconds، ping interval 15 seconds
- **معايير القبول:**
  1. **Spec review:** مواصفة topic hierarchy موقعة من الفريق
  2. **Test vectors:** CBOR snapshots مع signatures محققة ضد test vectors
  3. **Simulation:** 1000 device simulation مع network partitions — لا فقدان snapshots
  4. **Fuzzing:** MQTT packet fuzzing على parser — لا panics

### حزمة 9: إضافة MQTT Benchmark Suite في tools/
- **الملف المستهدف:** `tools/mqtt_benchmark/` (جديد)
- **التغييرات:**
  - Benchmark harness يقارن `rumqttc` vs `mqtt-glide` vs `rusty_rtos_mqtt`
  - Metrics: throughput (msg/s)، latency (p50/p95/p99)، memory، CPU تحت الحمل
  - Scenarios: single client، 100 clients، 1000 clients، network jitter، reconnect storms
  - CI integration: run nightly، track regressions
- **معايير القبول:**
  1. **Runnable:** `cargo run --release` ينتج تقرير JSON مع جميع المقاييس
  2. **Baseline:** نتائج baseline مسجلة للثلاثة عملاء
  3. **Regression gate:** CI يفشل إذا throughput انخفض >10% أو latency p99 زاد >20%

---

## ملخص الدورة
| ميزة | قرار | أولوية | تسليم للتنفيذ |
|------|--------|--------|----------------|
| MQTT 5 Client Strategy (Multi-client) | **تبنّى** (rumqttc + mqtt-glide + rusty_rtos_mqtt) | HIGH | 3 حزم: STRUCTURE.md matrix، ARCHITECTURE.md protocol، tools/benchmark |
| rumqttc v0.24+ for Android | **تبنّى** | HIGH | ضمن حزمة 7 |
| mqtt-glide for Server | **تبنّى** | MEDIUM | ضمن حزمة 7 |
| rusty_rtos_mqtt for Embedded | **تبنّى** | MEDIUM (Phase 6) | ضمن حزمة 7 |

**سطر المراقبة:**
```
research:AURES-FAMILY:5:4:MQTT 5 multi-client strategy (rumqttc/mqtt-glide/rusty_rtos_mqtt) adopted
```

---

## إجمالي الحزم عبر 4 دورات: **9 حزم جاهزة للتنفيذ**
1. ARCHITECTURE.md — DNS core + UniFFI (Cycle 2)
2. STRUCTURE.md — Android build مع UniFFI (Cycle 2)
3. PROTECTION_SCREENS.md — Android 16+ integration (Cycle 2)
4. STRUCTURE.md — SQLCipher for Room (Cycle 3)
5. ROUTER_GATEWAY.md — Embassy embedded DNS (Cycle 3)
6. STRUCTURE.md — Compose Multiplatform path (Cycle 3)
7. STRUCTURE.md — MQTT Client Matrix (Cycle 4) ← **جديد**
8. ARCHITECTURE.md — MQTT 5 Protocol Spec (Cycle 4) ← **جديد**
9. tools/mqtt_benchmark/ — Benchmark Suite (Cycle 4) ← **جديد**