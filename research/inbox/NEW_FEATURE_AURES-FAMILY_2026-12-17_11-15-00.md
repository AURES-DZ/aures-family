# NEW_FEATURE_AURES-FAMILY_2026-12-17_11-15-00
**المشروع:** AURES-FAMILY
**النوع:** research_discovery
**الدورة:** Cycle 2 (Research & Discovery) — Rotation Mode Active

---

## 1. hickory-dns v0.26.4 — نواة DNS المعتمدة لـ Phase 1 MVP
**المصدر:** crates.io, docs.rs, lib.rs, GitHub org hickory-dns, DEV Community article
**ما يحل:** نواة DNS Rust ناضجة تدعم DNSSEC، DoT، DoH، DoQ، DoH3 مع async Tokio، قابلة للاستخدام كـ stub resolver، forwarding resolver، recursive resolver (experimental)، و authoritative server.
**كيف تعمل:** 
- `hickory-proto`: بروتوكول منخفض المستوى (encoding/decoding/transports)
- `hickory-resolver`: stub/forwarding resolver — drop-in replacement لـ OS resolver
- `hickory-server`: authoritative server library
- `hickory-client`: query/update/notify operations
- تشفير قابل للتبديل: `aws-lc-rs` (مفضل للأداء والحجم) أو `ring` عبر feature flags
**تكلفة التكامل:** متوسطة — استبدال أي تنفيذ DNS مخصص بـ `hickory-resolver` + `hickory-proto`؛ يتطلب tokio runtime و feature flags للبروتوكولات المطلوبة.
**مخاطر:** 
- Recursive resolver ما زال experimental
- Server binary ليس جاهزًا للإنتاج الحرجة حتى 1.0
- حجم التبعيات: ~25-76MB، ~1.5M SLoC
**القرار:** **تبنّى** لـ Phase 1 DNS MVP — البديل القياسي في Rust لـ DNS مشفر مع دعم DNSSEC كامل. يتطابق مع قرار ARCHITECTURE.md:44-47 (Rust core، DoQ أساسي، DoH3/DoT احتياطي، DNSSEC).

---

## 2. Android 16/17 Parental Controls Hub — تكامل النظام
**المصدر:** Android Authority, How-To Geek, Boomerang, Google Blog, The High Tech Society
**ما يحل:** Android 16 QPR2 beta يقدم "Parental Controls hub" مدمج في Settings — 4 أنواع تحكم أساسية: screen time limits، downtime schedules، individual app limits/blocking، mature-content filtering. موحد مع Family Link.
**كيف تعمل:** 
- تحكم PIN محلي على الجهاز (لا تطبيق إضافي مطلوب)
- Family Link للم الإدارة عن بعد متعددة الأجهزة
- يعمل على Android 16+ قياسي، Family Link للأقدم
**تكلفة التكامل:** منخفضة — تصميم AURES يجب أن يتكامل مع/يكمل هذه الأدوات النظامية، لا يتنافس معها.
**مخاطر:** 
- AURES يقدم حماية أعمق (DNS-level، VPN-based) تتجاوز ما توفره أدوات النظام
- يجب توضيح الفرق للمستخدمين (AURES = network-level protection + cross-device sync + institutional edition)
**القرار:** **تبنّى** كفرصة تكامل — إضافة قسم في Blueprint للتوافق مع أدوات النظام Android 16+، وعدم إعادة اختراع ما يوفره النظام.

---

## 3. Acutis Firewall (phasnox/acutis_firewall_android) — مرجع مفتوح المصدر
**المصدر:** GitHub, Factually, Acutis docs
**ما يحل:** تطبيق رقابة أبوية مفتوح المصدر لـ Android يستخدم VpnService لـ DNS filtering محلي — يحظر adult content، malware، gambling، مع screen-time limits و uninstall protection.
**كيف تعمل:** 
- VPN-based DNS filtering: يعترض استعلامات DNS محلياً
- لا خادم خارجي مطلوب — كل التصفية على الجهاز للخصوصية
- يعمل عبر التطبيقات التي تستخدم DNS النظام
- Kotlin + Jetpack Compose Material 3، Min SDK 29، Target SDK 36 (Android 16)
- Room للـ blocklists و time rules، Encrypted DataStore للـ PIN، Hilt للـ DI
- Foreground Service للـ VPN
**تكلفة التكامل:** مرجعية فقط — كود مفتوح (GPL-3.0)، يمكن دراسة الأنماط ونقل الأفكار.
**مخاطر:** 
- ترخيص GPL-3.0 قد يتطلب opensourcing كود AURES إذا استخدم كود مباشر
- AURES يستهدف نطاق أوسع (عائلي + مؤسسي + ذكاء محلي + استرداد)
**القرار:** **أرشف** كمرجع تصميمي — دراسة أنماط VpnService، blocklist management، time rules، PIN storage، لكن لا اعتماد مباشر لل코드 (ترخيص + نطاق مختلف).

---

## 4. UniFFI 0.32+ — معيار Rust↔Kotlin/Android 2026
**المصدر:** Mozilla/uniffi-rs, romm-rust-android, davthecoder, DEV Community, DeepWiki
**ما يحل:** توليد bindings تلقائي من Rust إلى Kotlin/Swift عبر IDL — يزيل boilerplate JNI اليدوي. مستخدم في Firefox Android، Element X (matrix-rust-sdk).
**كيف تعمل:** 
- تعريف واجهة في UDL (UniFFI Definition Language)
- `uniffi-bindgen` يولد Kotlin bindings + Rust scaffolding
- `cargo-ndk` للبناء لأهداف Android (arm64-v8a, armeabi-v7a, x86_64)
- تعبئة كـ AAR للتوزيع
- يمر عبر JNA (الذي يركب على JNI) — تكلفة استدعاء أعلى من JNI يدوي لكن إنتاجية أعلى
**تكلفة التكامل:** منخفضة-متوسطة — إعداد أولي لـ build system، ثم تطوير سريع للواجهة.
**مخاطر:** 
- إصدار uniffi في Cargo.lock مقفل — bump يتطلب إعادة توليد
- Hot paths (per-frame) تظل JNI يدوي
**القرار:** **تبنّى** لـ Phase 1/2 Rust core ↔ Android integration — يتطابق مع قرار ARCHITECTURE.md:45 (JNI/UniFFI للربط) و STRUCTURE.md:84-85. معيار 2026 للإنتاج.

---

## 5. BlockAds / ClearScreen / dns-filter ecosystem — أنماط blocklist
**المصدر:** GitHub topics dns-filter، Factually roundup
**ما يحل:** مشاريع مفتوحة المصدر لـ DNS/ad blocking على Android باستخدام VpnService أو iptables (root mode). BlockAds يستخدم memory-efficient filtering، ClearScreen fork من BlockAds مع 18.6k offline rules + 3.2k domestic domains.
**القرار:** **أرشف** كمراجع لأنماط blocklist (trie، bloom filter، offline rules) — AURES سيبني blocklist خاص به متوافق مع سياسة الخصوصية المحلية.

---

## 6. Rust async crypto: aws-lc-rs vs ring 2026
**الملاحظة:** hickory-dns يدعم كلاهما عبر feature flags. aws-lc-rs (AWS fork من BoringSSL) مفضل للأداء والحجم الأصغر، ring أكثر نضجاً.
**القرار:** **أجل** — تقييم عند كتابة Rust core (Phase 1 implementation) مع تثبيت feature flags بناءً على benchmarks حقيقية.

---

## ملخص الدورة
| ميزة | قرار | أولوية | تسليم للتنفيذ |
|------|--------|--------|----------------|
| hickory-dns v0.26.4 | **تبنّى** (Phase 1 DNS MVP) | HIGH | مواصفات تكامل في `docs/ARCHITECTURE.md` تحديث |
| Android 16 Parental Controls Hub | **تبنّى** (تكامل Blueprint) | MEDIUM | إضافة قسم توافق في `RESEARCH_BLUEPRINT_PROTECTION_SCREENS.md` |
| Acutis Firewall (open source ref) | **أرشف** (مرجع تصميمي) | LOW | لا إجراء — للاطلاع فقط |
| UniFFI 0.32+ | **تبنّى** (Rust↔Kotlin bridge) | HIGH | مواصفات build في `STRUCTURE.md` تحديث |
| BlockAds/ClearScreen patterns | **أرشف** (مرجع blocklist) | LOW | لا إجراء |
| aws-lc-rs vs ring | **أجل** (Phase 1 bench) | MEDIUM | قرار لاحق |

**سطر المراقبة:**
```
research:AURES-FAMILY:6:3:hickory-dns v0.26.4 + UniFFI 0.32 adopted for DNS MVP
```

---

## حزم جاهزة للتنفيذ لـ AURESExec (بدون انتظار اعتماد)

### حزمة 1: تحديث ARCHITECTURE.md — نواة DNS و UniFFI
- إضافة مواصفات تكامل hickory-dns مع feature flags المقترحة
- توثيق UniFFI 0.32+ كمعيار الربط مع build steps
- ملف: `docs/ARCHITECTURE.md` (قسم "المكونات والبروتوكولات" + جديد "Rust-Android Bridge")

### حزمة 2: تحديث STRUCTURE.md — Android build مع UniFFI
- إضافة قسم `ffi/` لهيكل Rust crate مع UniFFI
- `cargo-ndk` targets، AAR packaging، Gradle integration
- ملف: `docs/STRUCTURE.md` (قسم Android app توسيع)

### حزمة 3: إضافة قسم توافق Android 16+ في Protection Screens
- توثيق كيف يكمل AURES أدوات النظام ولا يتنافس
- ملف: `docs/RESEARCH_BLUEPRINT_PROTECTION_SCREENS.md` (قسم جديد)

---

**جاهزية التسليم:** جميع الحزم أعلاه موثقة في هذا التقرير، جاهزة للإرسال لـ AURESExec عبر `session.send` عند اكتمال دورة التحسين والتشخيص الحالية.