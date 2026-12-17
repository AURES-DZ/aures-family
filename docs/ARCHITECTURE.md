# المعمارية — Architecture

## المستويات الأربعة (فصل حاسم)

| المستوى | السؤال الذي يجيب عنه |
|---|---|
| Control Plane | من يملك صلاحية تغيير السياسات؟ |
| Data Plane | كيف تُنفذ الحماية والاستعلامات محليًا؟ |
| Management Plane | كيف تُدار الأجهزة والمؤسسات؟ |
| Trust Plane | كيف تُثبت الهوية وتُراجع القرارات وتُسترد الحسابات؟ |

هذا الفصل يمنع أن يؤدي توقف واجهة الأب إلى توقف حماية الأبناء.

## الاستمرارية الرباعية

| المستوى | العقدة | الدور |
|---|---|---|
| 1 Primary | هاتف الأب (أو Hub على Mini PC/NAS) | سياسات، MQTT، تدقيق، DNS Hub، نسخ احتياطي |
| 2 Hot Standby | هاتف الأم | Heartbeat، نسخة قواعد مشفرة، تولي الخدمات المفوضة |
| 3 Local Mesh | Wi-Fi LAN / Wi-Fi Direct / BLE | أوامر ورسائل محدودة محليًا |
| 4 Autonomous | جهاز الطفل | Rust DNS + لقطة سياسات مشفرة موقعة + جداول محلية |

**Authority Lease & Fencing:** لكل فترة قيادة رقم Epoch متزايد؛ كل أمر يحمل
مصدره وإصداره ومعرفًا فريدًا (Idempotency ضد تكرار MQTT QoS 1)؛ عند عودة الأب
تُصالح التغييرات بدل استبدالها؛ لا قائدي كتابة متزامنين لنفس النطاق.
الأم لا تصبح مالكة جديدة عند غياب الأب — تعمل ضمن تفويضها.
تنبيه صدق: لا ضمان استمرارية 100% على Android (بطارية/Doze/شركات مصنعة) —
الهدف استمرارية الحماية المحلية.

## الحسابات والصلاحيات

Tenant لكل أسرة/مؤسسة. الأدوار: Owner (أب)، Deputy Guardian (أم)،
Child/Member، Technical Delegate (نطاق+مدة+قابل للإلغاء الفوري)،
School Admin، Teacher/Supervisor، IT Admin، Organization Owner،
Platform Operator (دعم دون وصول افتراضي لمحتوى الأسرة).
الأب يعتمد التغييرات الدائمة؛ الأم تدير المؤقت ضمن تفويضها وتقترح الدائم.
بطاقة الطفل تعرض دائمًا صاحب السلطة ونطاق أي مفوّض ومدته.
(توسعة مطلوبة في Phase 0.5: Family Graph بدل شجرة صلبة — حضانة/خلافة/تعدد أسر؛ انظر REVIEW_GAPS.)

## المكونات والبروتوكولات (قرارات نهائية)

| المجال | القرار |
|---|---|
| DNS Core / Network | Rust (Trie عكسية + Hash + Bloom اختياري)، Cache يحترم TTL |
| Android | Kotlin + Compose + VpnService؛ JNI/UniFFI للربط |
| المزامنة | MQTT 5 over TLS (QoS 1 + Idempotency) + Signed Snapshots + ACK |
| DNS المشفر | DoQ أساسي، DoH3/DoT احتياطي؛ Pinning؛ IPv4/IPv6 |
| الإدارة | HTTPS |
| التخزين | SQLite WAL (مشفر)، مفاتيح في Android Keystore |
| التوقيع | Ed25519؛ (Phase 0.5: تقييم Hybrid PQ) |
| الخاص | WireGuard اختياري — لا ينشئ Mesh وحده (يحتاج Rendezvous/Relay) |
| الاكتشاف/الإقران | mDNS + QR/NFC/BLE |
| AI محلي | LiteRT/llama.cpp (1.5–3B INT4) + SQLite FTS5 Micro-RAG — مسودة سياسة فقط، تنفيذ بعد تحقق وموافقة |
| المؤسسات | Multi-Tenant؛ Web+TS؛ فصل Personal عن Organization-Owned |

---

## MQTT 5 Sync Protocol Specification (حزمة 8، دورة 4)

**القرار:** **تبنّى** (Research Cycle 4) — مواصفة تفصيلية لبروتوكول المزامنة المعتمد في `ARCHITECTURE.md:46`.

### Topic Hierarchy
```
aures/{tenant}/{device}/{direction}/{type}

حيث:
- tenant: family-<id> أو school-<id> أو org-<id> (tenant ID)
- device: device-<ULID> (معرف فريد للجهاز)
- direction: up (device → hub) | down (hub → device)
- type: snapshot | policy | ack | status | command | heartbeat
```

**أمثلة عملية:**
| المسار | الاتجاه | النوع | الوصف |
|--------|---------|-------|-------|
| `aures/family-123/device-abc/up/snapshot` | up | snapshot | Child Agent → Hub: لقطة سياسات موقعة |
| `aures/family-123/device-abc/down/policy` | down | policy | Hub → Child Agent: تحديث سياسة (delta أو full) |
| `aures/family-123/device-abc/up/ack` | up | ack | Child Agent → Hub: Application-level ACK |
| `aures/family-123/device-abc/up/status` | up | status | Device heartbeat/health |
| `aures/school-456/class-7/device-xyz/down/command` | down | command | Institutional: أمر مشرف |

### QoS & Reliability Policy
- **QoS 1 mandatory** لجميع الرسائل الحرجة:
  - Snapshots (up/down)
  - Policy updates (down)
  - Application ACKs (up)
  - Commands (down, institutional)
- **QoS 0** للرسائل غير الحرجة:
  - Heartbeat/status (up، مع Last Will للتعويض)
  - Telemetry (اختياري)

### Idempotency (ضمان التنفيذ مرة واحدة)
كل رسالة حرجة تحمل **ثلاثة حقول إلزامية** في payload:

| الحقل | النوع | الوصف |
|-------|------|-------|
| `message_id` | ULID (26 char) | معرّف فريد متزايد (monotonic، globally unique) |
| `timestamp` | u64 (Unix millis) | وقت الإرسال، للحماية من replay (تباين ±5s مسموح) |
| `signature` | Ed25519 (64 bytes) | توقيع على `message_id || payload || timestamp` |

**Verification Flow عند الاستلام:**
1. تحقق `signature` بمفتاح المرسل العام
2. تحقق `timestamp` ضمن نافذة ±5s من وقت الاستلام
3. تحقق `message_id` غير مستخدم مسبقاً (في sliding window 10k IDs)
4. إذا الكل صالح: معالجة + تخزين `message_id` + إرسال Application ACK

### Signed Snapshot Format
**CBOR-encoded structure:**
```cbor
{
  "version": 1,
  "tenant_id": "family-123",
  "device_id": "device-abc",
  "epoch": 42,
  "policy_hash": "sha256:abcd...",      # hash للسياسة المطبقة
  "blocklist_hashes": {                 # hash لكل blocklist
    "adult": "sha256:...",
    "malware": "sha256:..."
  },
  "timestamp": 1734451200000,
  "signature": "ed25519:base64..."      # توقيع على كامل الهيكل أعلاه
}
```

**Verification:**
- Hub يوقع بـ Ed25519 private key (لكل tenant مفتاح خاص)
- Child Agent يحقق بـ public key (موزع عبر secure channel عند الإقران)
- أي تعديل على الـ payload يكشف فوراً

### Double-ACK Flow (للرسائل الحرجة)
```
Publisher (Hub/Device)                    Subscriber (Device/Hub)
     |                                         |
     |--- PUBLISH QoS 1 (message_id=ULID) --->|
     |                                         | معالجة + تحقق idempotency
     |<--- PUBACK (MQTT layer) ---------------|
     |                                         |
     |                                         |--- ApplicationAck (message_id) --->|
     |<--- ApplicationAck ---------------------|
     |                                         |
     ✅ Complete فقط بعد ApplicationAck
```

**Timeouts:**
- MQTT PUBACK: 10s (broker level)
- Application ACK: 30s (application level)
- Re-transmit بعد timeout مع نفس `message_id` (idempotent)

### Session Management
| البارامتر | القيمة | السبب |
|-----------|--------|-------|
| `clean_start` | `false` | Session persistence عبر إعادة الاتصال |
| `session_expiry_interval` | 604800 (7 days) | يكفي لفترات عدم الاتصال الطويلة |
| `keep_alive` | 30 seconds | كشف الانقطاع السريع |
| `ping_interval` | 15 seconds | نصف keep_alive للتأكد |

### Last Will & Testament
كل device عند الاتصال يرسل:
- **Topic:** `aures/{tenant}/{device}/up/status`
- **Payload:** `{"status":"offline","timestamp":<unix_millis>}`
- **QoS:** 1
- **Retain:** `true`

Hub يفسر استلام Last Will كـ device offline ويحدث حالة الجهاز.

### Reconnect & Resubscribe Logic
1. على `CONNACK` مع `session_present=false`: إعادة الاشتراك في جميع topics المطلوبة
2. على `CONNACK` مع `session_present=true`: الجلسة مستعادة، لا حاجة للاشتراك
3. عند انقطاع الشبكة: `rumqttc`/`mqtt-glide` يتعامل مع إعادة الاتصال التلقائي (مع backoff)
4. Embedded (`rusty_rtos_mqtt`): application-driven reconnect مع exponential backoff

### Acceptance Tests (4)
1. **Spec Review:** مواصفة topic hierarchy و QoS موقعة من الفريق
2. **Test Vectors:** CBOR snapshots مع signatures محققة ضد test vectors معروفة
3. **1000-Device Simulation:** network partitions محاكاة — لا فقدان snapshots، جميع الأجهزة تتلقى policy updates
4. **Fuzzing:** MQTT packet fuzzing على parser — لا panics، لا memory safety violations

---

## Rust-Android Bridge — مواصفات تكامل hickory-dns و UniFFI

### hickory-dns v0.26.4 — نواة DNS المعتمدة لـ Phase 1 MVP

**المصدر:** crates.io, docs.rs, lib.rs, GitHub org hickory-dns  
**القرار:** **تبنّى** لـ Phase 1 DNS MVP — البديل القياسي في Rust لـ DNS مشفر مع دعم DNSSEC كامل. يتطابق مع قرار ARCHITECTURE.md:44-47 (Rust core، DoQ أساسي، DoH3/DoT احتياطي، DNSSEC).

**مكونات hickory-dns المستهدفة:**
- `hickory-proto`: بروتوكول منخفض المستوى (encoding/decoding/transports)
- `hickory-resolver`: stub/forwarding resolver — drop-in replacement لـ OS resolver
- `hickory-server`: authoritative server library (experimental، للاستخدام المستقبلي)
- `hickory-client`: query/update/notify operations

**Feature Flags المقترحة للتشفير:**
- `tls-aws-lc-rs` — TLS مع aws-lc-rs (مفضل للأداء والحجم)
- `https-aws-lc-rs` — DoH/HTTPS مع aws-lc-rs
- `quic-aws-lc-rs` — DoQ/QUIC مع aws-lc-rs
- `h3-aws-lc-rs` — DoH3/HTTP3 مع aws-lc-rs

**بديل:** `ring` عبر feature flags (أكثر نضجاً، حجم أكبر) — قرار مؤجل لـ Phase 1 benchmarks حقيقية.

**مخاطر موثقة:**
- Recursive resolver ما زال experimental
- Server binary ليس جاهزًا للإنتاج الحرجة حتى 1.0
- حجم التبعيات: ~25-76MB، ~1.5M SLoC
- تكلفة التكامل: متوسطة — استبدال أي تنفيذ DNS مخصص بـ `hickory-resolver` + `hickory-proto`؛ يتطلب tokio runtime

---

### UniFFI 0.32+ — معيار Rust↔Kotlin/Android 2026

**المصدر:** Mozilla/uniffi-rs, romm-rust-android, davthecoder, DEV Community  
**القرار:** **تبنّى** لـ Phase 1/2 Rust core ↔ Android integration — معيار 2026 للإنتاج.

**كيف تعمل:**
- تعريف واجهة في UDL (UniFFI Definition Language)
- `uniffi-bindgen` يولد Kotlin bindings + Rust scaffolding
- `cargo-ndk` للبناء لأهداف Android (arm64-v8a, armeabi-v7a, x86_64)
- تعبئة كـ AAR للتوزيع
- يمر عبر JNA (الذي يركب على JNI) — تكلفة استدعاء أعلى من JNI يدوي لكن إنتاجية أعلى

**Build Steps:**
1. تعريف الواجهات في ملفات `.udl` داخل `rust-core/ffi-bridge/`
2. `cargo install cargo-ndk uniffi-bindgen` (أو عبر `cargo-binstall`)
3. `uniffi-bindgen generate src/ffi.udl --language kotlin --out-dir ../android/guardian/src/main/java`
4. `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release`
5. نسخ `target/*/release/libaures_ffi.so` إلى `android/guardian/src/main/jniLibs/<arch>/`
6. تعبئة الـ bindings المولدة والـ .so كـ AAR عبر Gradle

**مخاطر موثقة:**
- إصدار uniffi في Cargo.lock مقفل — bump يتطلب إعادة توليد
- Hot paths (per-frame) تظل JNI يدوي
- تكلفة استدعاء JNA أعلى من JNI يدوي للمسارات الحرجة

فصل الخصوصية: Personal Device — سيادة الأسرة فوق تفويض المدرسة ولا تجاوز
للحظر الصارم؛ Organization-Owned — عقد المؤسسة المعلن؛ Work Profile للموظف الشخصي.

## إدارة التطبيقات — تصحيحات هندسية ملزمة

- `addDisallowedApplication()` = استثناء من VPN وليس حجب إنترنت — ممنوع استعماله كحجب تطبيق.
- الحجب الشبكي وتعليق التطبيق وإدارة الجهاز عمليات مختلفة: Family Mode (مراقبة + شبكة)
  مقابل Managed Mode بـ Device Owner (`setPackagesSuspended`, `setUninstallBlocked`, Always-on VPN).
- `dpm set-device-owner` مسار إعداد إداري مشروط بأجهزة غير مهيأة، لا زر عام.

## DNS والفلاتر

16 فئة (Adult, Child Safety, Malware, Phishing, Scam, Ads, Trackers, Social,
Streaming, Gaming, Gambling, Proxy&VPN, Encrypted DNS, Safe Search, Educational, Custom).
مصادر: HaGeZi، OISD، StevenBlack، URLhaus + مصادر تصيد — كل مصدر بإصدار/ترخيص/تداخل/
تحديث تفاضلي/تراجع. جودة الفلاتر (False Positives) حالة معروضة لا خفية.
Encrypted Protocol Defense: كشف/تقليل تجاوز DoT/DoQ/DoH وتسرب DNS والأنفاق —
دون وعد بمنع كل DoH (يمكن عبر HTTPS/443). حدود ECH/SNI موثقة: التحليل طبقة ثقة
إضافية وليس فك تشفير.

## الأمان والامتثال

TLS 1.3 + mTLS، منع Replay والأوامر القديمة، إلغاء شهادة الجهاز المفقود فوريًا،
تدقيق Append-only بسلسلة تجزئة ونقاط تحقق موقعة. Google Play: إفصاح بارز عن VPN،
تشفير النفق، إشعار دائم، IsMonitoringTool عند الانطباق، حظر تتبع الزوج/الزوجة
والتجسس الخفي، مشاركة شاشة بموافقة مستقلة لكل جلسة (MediaProjection) — رفض المشاركة
لا يتحول عقوبة. الامتثال القانوني الجزائري (قانون 18-07 إلخ) في Phase 0.5.

## بوابات الجودة (أهداف قياس لا ضمانات)

p95: Cache Hit ≤5ms محليًا · مطابقة القواعد ≤2ms مرجعيًا · أمر تحكم ≤5s على شبكة
اختبار · تنفيذ أثر MQTT مرة واحدة رغم التكرار · Offline: السياسات والجداول تعمل ·
Restore ناجح بفحص سلامة · لا ثغرات حرجة/عالية قبل الإطلاق. تُثبت الأرقام على
أجهزة مرجعية موثقة قبل أي تسويق بها.

## ادعاءات ممنوعة (أخطاء هندسية إن اعتُمدت ضمانات)

توفر 100% · SNI يكشف كل HTTPS · حجب DoH بالكامل · WireGuard=Mesh وحده ·
MQTT QoS1 = تنفيذ مرة واحدة · إغلاق جميع التطبيقات بالقوة · منع إزالة للجميع ·
حجب كل الصور قبل ظهورها · مشاركة شاشة إجبارية · استرداد في 10 ثوانٍ مضمون ·
0.5ms/25MB كمواصفات ثابتة.

## استهلاك MCP الموثوق المشترك (مطلب مستقبلي مؤجل — بلا تنفيذ الآن)

- **الموضع:** AURES مستهلِك/مضيف مستقبلي لا مالك للبنية. المعيار
  والقناة والشهادة المركزية الوحيدة (mTLS على هاتف المستخدم) يملكها
  Phone Server؛ ممنوع أي شهادة/قناة MCP موازية داخل هذا المشروع.
- **القراءة أولًا:** حالة/سجلات/أعطال/نتائج الخدمات والتطبيقات
  المحلية — Forgejo المحلي وخدمات الجهاز الآن، وتطبيق العائلة
  لاحقًا — قراءة فقط إلى أن تُفتح بوابة التدخل.
- **التدخل متدرج الصلاحيات لاحقًا:** أي فعل كتابي عبر أدنى صلاحية
  كافية، مسجل وقابل للتراجع، ويمر ببوابات المشروع ودفعاته؛ لا
  يتجاوز بوابة Phase 0.5، ولا تجميد دفع GitHub (فوترة)، ولا فصل
  المستودعَين الخاص/العام.
- **حدّ الاعتماد:** MCP طبقة تحليل وتشغيل لا Data Plane — غيابه لا
  يعطّل الحماية المحلية أبدًا (لا سحابة إلزامية، `README.md:25`).
  تفاصيل البوابة ومعايير القبول في
  [خارطة الطريق](ROADMAP.md) (قسم المطلب المؤجل في الخاتمة).
