# NEW_FEATURE_AURES-FAMILY_2026-12-17_10-30-00
**المشروع:** AURES-FAMILY
**النوع:** research_discovery
**الدورة:** Cycle 1 (Research & Discovery)

---

## 1. hickory-dns (formerly trust-dns) v0.26.x — نواة DNS لـ AURES
**المصدر:** crates.io, docs.rs, lib.rs, GitHub org hickory-dns
**ما يحل:** توفير نواة DNS Rust ناضجة تدعم DNSSEC، DoT، DoH، DoQ، DoH3 مع async Tokio، قابلة للاستخدام كـ stub resolver، forwarding resolver، recursive resolver (experimental)، و authoritative server.
**كيف تعمل:** 
- `hickory-proto`: بروتوكول منخفض المستوى (encoding/decoding/transports)
- `hickory-resolver`: stub/forwarding resolver — drop-in replacement لـ OS resolver
- `hickory-server`: authoritative server library
- `hickory-client`: query/update/notify operations
- تشفير قابل للتبديل: `aws-lc-rs` أو `ring` عبر feature flags
**تكلفة التكامل:** متوسطة — استبدال أي تنفيذ DNS مخصص بـ hickory-resolver + hickory-proto؛ يتطلب tokio runtime و feature flags للبروتوكولات المطلوبة.
**مخاطر:** 
- Recursive resolver ما زال experimental
- Server binary ليس جاهزًا للإنتاج الحرجة حتى 1.0
- حجم التبعيات: ~25-76MB، ~1.5M SLoC
**القرار:** **تبنّى** لـ Phase 1 DNS MVP — البديل القياسي في Rust لـ DNS مشفر مع دعم DNSSEC كامل. يتطابق مع قرار ARCHITECTURE.md:44-47 (Rust core، DoQ أساسي، DoH3/DoT احتياطي، DNSSEC).

---

## 2. Jetpack Compose April 2026 (BOM 2026.04.01) — تحديثات UI لـ Android App
**المصدر:** Android Developers Blog
**ما يحل:** تحديثات Compose runtime، Preview wrappers، Composition host defaults، Flexbox/Grid layouts القادمة.
**كيف تعمل:** 
- `HostDefaultProvider` / `LocalHostDefaultProvider` للخدمات على مستوى المضيف
- `compositionLocalWithHostDefaultOf` لـ CompositionLocal مع fallback للمضيف
- `compileSdk 37` مع AGP 9 في Compose 1.12.0 القادم
**تكلفة التكامل:** منخفضة — تحديث BOM و AGP عند إنشاء المستودع الخاص (D5).
**مخاطر:** minSdk قد يرتفع؛ AGP 9 يتطلب migration.
**القرار:** **تبنّى** عند إنشاء مستودع الكود — التوصية D1 (Kotlin/Compose أصلي) تتوافق مع أحدث Compose BOM.

---

## 3. Android VpnService API — لا تغييرات جوهرية حديثة
**المصدر:** Android Developers Reference، Medium guides، GitHub samples
**ما يحل:** تأكيد أن VpnService API مستقر منذ API 26، ونمط `prepare()` → `Builder.establish()` هو المعتمد.
**القرار:** **أرشف** — لا ميزة جديدة، API مستقر وموثق في ARCHITECTURE.md:45.

---

## 4. Rust async ecosystem 2026 — tokio، aws-lc-rs، ring
**الملاحظة:** hickory-dns يستخدم tokio + aws-lc-rs/ring..aws-lc-rs مفضل للأداء والحجم الأصغر.
**القرار:** **أجل** — تقييم عند كتابة Rust core (Phase 1) مع تثبيت feature flags.

---

## ملخص الدورة
| ميزة | قرار | أولوية |
|------|--------|--------|
| hickory-dns v0.26.x | **تبنّى** (Phase 1 DNS MVP) | HIGH |
| Compose BOM 2026.04.01 | **تبنّى** (عند إنشاء repo) | MEDIUM |
| VpnService API | **أرشف** (مستقر، لا جديد) | LOW |
| aws-lc-rs vs ring | **أجل** (Phase 1 implementation) | MEDIUM |

**سطر المراقبة:**
```
research:AURES-FAMILY:4:2:hickory-dns v0.26.x adopted for DNS MVP
```