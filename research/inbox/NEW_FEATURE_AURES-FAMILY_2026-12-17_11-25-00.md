# NEW_FEATURE_AURES-FAMILY_2026-12-17_11-25-00
**المشروع:** AURES-FAMILY
**النوع:** research_discovery
**الدورة:** Cycle 3 (Research & Discovery) — Rotation Mode Active

---

## 1. Embassy + embassy-net — نواة DNS للـ Router/Gateway المدمج
**المصدر:** embassy.dev, docs.embassy.dev, crates.io, GitHub embassy-rs/embassy
**ما يحل:** إطار عمل embedded async حديث (no-std، no-alloc) مع `embassy-net` الذي يوفر DNS client مدمج، DHCPv4، TCP/UDP sockets — مصمم للأجهزة المدمجة (ESP32، RP2040، STM32، إلخ).
**كيف تعمل:** 
- `embassy-net`: network stack مدمج مع DNS query support
- يعمل مع `embedded-nal-async` traits للتوافق
- Executor تعاوني بدون dynamic allocation، single stack
- بديل لـ RTOS التقليدي — أسرع وأصغر
**تكلفة التكامل:** متوسطة — لـ Phase 6 Router/Gateway hardware device (RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md)
**مخاطر:** 
- DNS feature في embassy-net قد يكون له issues (موثق في GitHub issue #3026)
- يتطلب hardware مستهدف (ESP32-C3، RP2040-W، إلخ)
- محدود بـ embedded targets، ليس بديلاً لـ hickory-dns على Android/server
**القرار:** **تبنّى** لـ Phase 6 Router/Gateway — نواة DNS مدمجة للجهاز المنزلي المخصص. مكمل لـ hickory-dns (الذي يخدم Android/server)، ليس بديلاً.

---

## 2. Compose Multiplatform (Stable 2026) — مشاركة UI عبر Android/Desktop/iOS
**المصدر:** kotlinlang.org, JetBrains compose-multiplatform, KotlinConf 2026, Android Developers
**ما يحل:** إطار عمل UI declarative مشترك عبر Android، iOS، Desktop، Web مع Kotlin. Android/iOS/Desktop **Stable** وجاهز للإنتاج.
**كيف تعمل:** 
- Kotlin Multiplatform (KMP) يشارك business logic
- Compose Multiplatform (CMP) يشارك UI فوق KMP
- على Android يعمل على Jetpack Compose مباشرة — الكود الحالي ينتقل مباشرة
- iOS: embed في UIKit/SwiftUI، Desktop: JVM مع hardware acceleration، Web: تجريبي
- Compose 1.13.1 مستقر، 1.14.0-alpha02 متاح (Dec 2026)
**تكلفة التكامل:** منخفضة-متوسطة — إعداد KMP project structure، shared module، platform-specific entry points
**مخاطر:** 
- Web target ما زال تجريبي
- iOS يتطلب Xcode toolchain، signing، App Store review
- Desktop bundle size أكبر من native
- فريق AURES يركز على Android أولاً (D1 decision) — CMP يُفعّل لاحقاً لـ Desktop/Institutional web
**القرار:** **تبنّى** كـ مستقبل لمشاركة UI — تفعيل عند الحاجة لـ Desktop (Phase 4 Institutional) أو iOS. لا تغيير في D1 (Android Kotlin/Compose أولاً). توثيق في STRUCTURE.md كمسار مستقبلي.

---

## 3. SQLCipher for Room — قاعدة بيانات مشفرة بأداء محسن
**المصدر:** Zetetic discuss, Medium, GitHub sqlcipher/sqlcipher-android, ProAndroidDev
**ما يحل:** تشفير شفاف عالي الأداء لـ Room database على Android باستخدام SQLCipher (SQLite extension). تقارير benchmark تظهر **أداء أفضل** في read/write مع التشفير (!).
**كيف تعمل:** 
- Room + SQLCipher integration عبر `sqlcipher-android` library
- مفاتيح التشفير في Android Keystore (يتطابق مع ARCHITECTURE.md:49)
- يدعم migrations مشفرة
- SQLCipher 4.x مع Room 2.8+
**تكلفة التكامل:** منخفضة — استبدال SQLite implementation في Room، إضافة dependency، تكوين Keystore
**مخاطر:** 
- First unlock أبطأ ~4x في بعض الإصدارات (Room 2.8.4 + sqlcipher 4.17.0) — يتطلب testing
- Concurrent operations تحتاج انتباه خاص
- GPL/commercial licensing لـ SQLCipher
**القرار:** **تبنّى** لتنفيذ ARCHITECTURE.md:49 ("SQLite WAL مشفر، مفاتيح في Android Keystore") — البديل القياسي الإنتاجي. توثيق feature flags وإصدار مختبر في STRUCTURE.md.

---

## 4. Rust 2026 Edition / async-std discontinued — تحديث نظام البناء
**الملاحظة:** async-std أوقف رسمياً (March 2025)، Tokio هو canonical async runtime. Rust 2024 edition مستقر، 2027 edition قادم.
**القرار:** **أرشف** — مشروع AURES يستخدم Tokio بالفعل (hickory-dns يتطلب Tokio)، لا إجراء مطلوب.

---

## ملخص الدورة
| ميزة | قرار | أولوية | تسليم للتنفيذ |
|------|--------|--------|----------------|
| Embassy + embassy-net (embedded DNS) | **تبنّى** (Phase 6 Router/Gateway) | MEDIUM | مواصفات في `RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md` تحديث |
| Compose Multiplatform Stable | **تبنّى** (مسار مستقبلي UI sharing) | LOW | توثيق في `STRUCTURE.md` كخيار Phase 4+ |
| SQLCipher for Room | **تبنّى** (Android encrypted DB) | HIGH | مواصفات في `docs/STRUCTURE.md` (Android app قسم) + `ARCHITECTURE.md` تأكيد |
| async-std discontinued | **أرشف** (لا إجراء) | NONE | لا إجراء |

**سطر المراقبة:**
```
research:AURES-FAMILY:4:3:SQLCipher for Room + Embassy embedded DNS + Compose Multiplatform adopted
```

---

## حزم جاهزة للتنفيذ لـ AURESExec (دورة 3)

### حزمة 4: تحديث STRUCTURE.md — Android encrypted database (SQLCipher)
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم Android app)
- **التغييرات:**
  - إضافة مواصفات SQLCipher for Room integration
  - Dependency: `sqlcipher-android:4.6.x` (أو أحدث مستقر مختبر)
  - Room database class مع `SupportFactory` مخصص للـ encryption
  - Android Keystore key generation/storage flow
  - Migration strategy للقاعدة المشفرة
  - Performance testing checklist (first unlock، concurrent ops)
- **السند:** Research Cycle 3 — قرار "تبنّى" لـ SQLCipher for Room، يتطابق مع ARCHITECTURE.md:49

### حزمة 5: تحديث RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md — Embassy embedded DNS
- **الملف المستهدف:** `docs/RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md`
- **التغييرات:**
  - إضافة قسم "Embedded DNS Core (Phase 6)" يحدد embassy-net كحل DNS للجهاز المدمج
  - Hardware targets: ESP32-C3، RP2040-W، STM32H7 (مع WiFi/إيثرنت)
  - embassy-net DNS client configuration
  - تكامل مع hickory-dns upstream (الجهاز المدمج يوجه استعلامات لـ Rust core المركزي)
  - Power/performance profile للـ embedded context
- **السند:** Research Cycle 3 — قرار "تبنّى" لـ Embassy لـ Phase 6

### حزمة 6: توثيق Compose Multiplatform Path في STRUCTURE.md
- **الملف المستهدف:** `docs/STRUCTURE.md` (قسم مستقبلي/ملحق)
- **التغييرات:**
  - إضافة قسم "Future: Compose Multiplatform (Phase 4+)" يوثق المسار
  - KMP project structure: `shared/` module مع `androidMain`، `desktopMain`، `iosMain`
  - Shared UI components: Guardian Home screens، Protection screens، Settings
  - Platform-specific: VpnService (Android only)، System tray (Desktop)، App Store (iOS)
  - CI matrix لـ Android/Desktop/iOS
- **السند:** Research Cycle 3 — قرار "تبنّى" كمسار مستقبلي، لا تغيير في D1

---

**جاهزية التسليم:** جميع الحزم الثلاث موثقة في هذا التقرير، جاهزة للإرسال لـ AURESExec.