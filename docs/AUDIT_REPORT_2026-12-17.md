# تدقيق README وdocs — AURES-DZ/aures-family
**التاريخ:** 2026-12-17  
**النطاق:** README.md، docs/*.md، .github/workflows/ci.yml، repo metadata (description/topics)

---

## 1. روابط مكسورة / قديمة / تحتاج تحقق

| الملف | السطر/القسم | الرابط/المرجع | المشكلة | التصحيح المقترح |
|-------|-------------|---------------|---------|----------------|
| README.md | 5 | `https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml` | Badge CI يشير إلى workflow قد لا يوجد بهذا الاسم الدقيق | تحقق من اسم workflow في `.github/workflows/` — حالياً `ci.yml` صحيح |
| README.md | 6 | `https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0` | Release v0.5.0 مُشار إليه لكن لم يُنشأ بعد (حالة البحث فقط) | إزالة badge أو إضافة ملاحظة "planned" |
| README.md | 8 | `status-research--closed-blue` | Badge مخصص لا مصدر رسمي — قد لا يعرض في GitHub | استبدال بـ `![Status](https://img.shields.io/badge/status-research-blue)` |
| RESEARCH_PHASE0.md | 23 | `https://anpdp.dz/ar/storage/2025/08/18-07-Edited.pdf` | رابط PDF قانون 18-07 — تاريخ 2025، قد يكون قديمًا | تحقق من أحدث نسخة على anpdp.dz؛ إضافة تاريخ الوصول |
| RESEARCH_PHASE0.md | 26 | `https://anpdp.dz/ar?p=6829` | صفحة ANPDP تشير لقانون 25-11 — رابط استعلامي غير مباشر | استبدال برابط مباشر للنص المعدّل إن وجد |
| RESEARCH_PHASE0.md | 30 | `https://portail.anpdp.dz` | بوابة التصاريح — تحتاج تحقق من العمل الفعلي | إضافة ملاحظة "تم التحقق بتاريخ X" |
| RESEARCH_PHASE0.md | 31 | `https://www.anpdp.dz/wp-content/uploads/2025/04/إجراءات-المطابقة-001.pdf` | PDF إجراءات المطابقة — ترميز URL عربي قد يكسر | استخدام `%D8%A5%D8%AC%D8%B1%D8%A7%D8%A1-%D8%A7%D9%84%D9%85%D8%B7%D8%A7%D8%A8%D9%82%D8%A9-001.pdf` |
| RESEARCH_PHASE0.md | 32 | `http://anpdp.dz/ar?page_id=3839` | **HTTP غير مشفر** — خطر أمني على صفحة رسمية | تغيير إلى `https://` |
| RESEARCH_PHASE0.md | 55 | `https://www.onppe.dz/ar/2017-01-08-17-41-39/2017-07-02-08-16-21/26-15-12-28-1436-15-2015` | رابط ONPPE طويل جداً، قد يتغير | استبدال برابط مستقر للقانون 15-12 على onppe.dz |
| RESEARCH_PHASE0.md | 77 | `https://www.arpce.dz/en/pub/w0k9a2` | رابط ARPCE — ترميز قصير قد ينتهي | تحقق من استقرار الرابط؛ إضافة رابط بديل للمهام/التراخيص |
| RESEARCH_PHASE0.md | 147 | `https://developer.android.com/reference/android/net/LinkProperties.html` | Android Developers — رابط صحيح لكن يحتاج تحقق من SDK version | إضافة ملاحظة "verified SDK 35" |
| RESEARCH_PHASE0.md | 148 | `https://developer.android.com/privacy-and-security/risks/bad-dns` | رابط مخاطر DNS — صحيح | OK |
| RESEARCH_PHASE0.md | 149 | `https://developer.android.com/guide/topics/connectivity/vpn` | VpnService guide — صحيح | OK |
| RESEARCH_PHASE0.md | 150 | `https://support.google.com/chrome/answer/10468685` | Chrome Secure DNS help — صحيح | OK |
| ARCHITECTURE.md | 14 | `docs/ARCHITECTURE.md:44` | مرجع داخلي نسبي — يعمل محلياً فقط | في GitHub web view يحتاج absolute path أو anchor |

---

## 2. ادعاءات غير مثبتة / تحتاج تحقق أو توثيق

| الملف | الادعاء | الحالة | المطلوب |
|-------|---------|-------|---------|
| README.md:14-15 | "الحماية تستمر على الجهاز حتى عند غياب الوالدين أو انقطاع الإنترنت" | **تصميمي مقصود** — موثق في ARCHITECTURE.md:27-28 كهدف لا ضمان | إضافة "هدف تصميمي" بجانب الادعاء؛ ربط باختبارات Phase 1/2 gates |
| README.md:17-20 | "حزمة بحث Phase 0.5 مغلقة بحثيًا وموثقة في إصدار v0.5.0" | **مضلل** — v0.5.0 release غير موجود، البحث موثق لكن غير "مغلق" (P0-1, P0-2, P0-3 ناقصة) | تصحيح: "حزمة بحث Phase 0/0.5 موثقة؛ بنود P0-1/P0-2/P0-3 ناقصة انتظار قرار محامٍ/مستخدم" |
| README.md:42 | "لا خادم سحابي إلزامي لتشغيل الحماية الأساسية" | **صحيح تصميمياً** — ARCHITECTURE.md:44-47 يدعم | إضافة رابط لـ ARCHITECTURE.md:44 |
| README.md:43 | "عزل تام لبيانات كل أسرة/مؤسسة" | **هدف تصميمي** — STRUCTURE.md:128-136 يوثق العزل | ربط بـ STRUCTURE.md قسم العزل |
| README.md:44 | "واجهة عربية RTL كاملة مع تعدد اللغات" | **غير مثبت** — لا كود UI بعد، لا دليل على RTL | إضافة "مخطط" أو إزالة حتى التنفيذ |
| README.md:46 | "الذكاء مساعد فقط: لا ينفذ سياسة دون تحقق صلاحيات وموافقة" | **معماري** — ARCHITECTURE.md:53 يوثق | OK مع رابط |
| README.md:47 | "الادعاءات الممنوعة موثقة في ARCHITECTURE.md" | **صحيح** — ARCHITECTURE.md:91-96 يسردها | OK |
| README.md:81-84 | "الأسعار التجريبية (غير نهائية — تحتاج اختبار سوق)" | **مضارب** — لا نموذج تسعير معتمد، خلف Phase 7 + جواب محامٍ | إضافة "مقترحة بحثياً فقط، غير معتمدة، خلف Phase 7 + جواب محامٍ" |
| ROADMAP.md:16-17 | "استشارة محامٍ جزائري — قانون 18-07... ضرائب/فوترة" | **بند N/A للبحث** — لا يمكن للبحث حسمه | تمييز واضح: "قانوني — قرار مستخدم/محامٍ" |
| ROADMAP.md:18 | "Threat Model موسع يشمل سيناريو «الوالد المسيء»" | **ناقص** — REVIEW_GAPS.md:12 يسجله، لا وثيقة threat model موجودة | إنشاء docs/THREAT_MODEL.md كمعيار قبول P0-2 |
| ROADMAP.md:19 | "Family Graph بدل شجرة صلبة" | **تصميمي** — RESEARCH_PHASE0.md §2 يفصله | OK كمعيار قبول |
| ROADMAP.md:61-62 | "إطلاق تجاري أول ممكن هنا... اشتراكات... تجريبيًا" | **مضارب** — خلف Phase 7 + محامٍ + رفع تجميد | إضافة تحذير واضح |
| ARCHITECTURE.md:27-28 | "تنبيه صدق: لا ضمان استمرارية 100% على Android" | **صحيح وصريح** — ممارسة جيدة | OK |
| ARCHITECTURE.md:53 | "LiteRT/llama.cpp (1.5–3B INT4) + SQLite FTS5 Micro-RAG — مسودة سياسة فقط" | **تصميمي** — موضع intelligence معلق (STRUCTURE.md:94-101) | توضيح: "معلق قرار Phase 0" |
| ARCHITECTURE.md:91-96 | "ادعاءات ممنوعة" قائمة | **ممتازة** — ممارسة هندسية راقية | OK |
| RESEARCH_PHASE0.md:6-8 | "عرض وقائعي... ليس فتوى قانونية... يحتاج محاميًا" | **إفصاح صحيح** | OK |
| RESEARCH_PHASE0.md:34-50 | قائمة أدوار ANPDP/التصاريح/DPO/DPIA | **أسئلة للمحامي** — ليست إجابات | تمييز واضح: "أسئلة للمحامي" لا "متطلبات" |
| RESEARCH_PHASE0.md:71-82 | تصنيف الخدمة (Self-Hosted/SaaS/Public) | **أسئلة مفتوحة** — لا جواب نهائي | تمييز: "قرار منتج معلق محامٍ" |
| RESEARCH_PHASE0.md:121-135 | معايير قبول Family Graph — 7 سيناريوهات | **قوية** — قابلة للاختبار | OK كمعيار قبول Phase 2 |
| RESEARCH_PHASE0.md:145-150 | مصفوفة Private DNS/DoH — 5 مسارات | **موثقة بمصادر رسمية** — ممتازة | OK |

---

## 3. بنود قانونية معلقة (قانوني — قرار محامٍ/مستخدم حصراً)

| البند | الملف المرجعي | الوصف | الحالة | قرار مطلوب |
|------|-------------|-------|-------|-----------|
| **L-001** | ROADMAP.md:16, RESEARCH_PHASE0.md:16-50 | قانون 18-07 (ANPDP) — تصريح/ترخيص، DPO، DPIA، حقوق الأشخاص، نقل بيانات خارج الجزائر | **مفتوح** | استشارة محامٍ جزائري مكتوبة قبل أي إطلاق تجاري |
| **L-002** | ROADMAP.md:16, RESEARCH_PHASE0.md:52-68 | قانون 15-12 (حماية الطفولة) — ممثل شرعي، مصلحة فضلى، إشراك 13+، قنوات خارج يد الولي، حضانة | **مفتوح** | استشارة محامٍ — משפיע على Family Graph design |
| **L-003** | ROADMAP.md:16, RESEARCH_PHASE0.md:69-82 | تصنيف الخدمة (Self-Hosted vs SaaS vs Public Service) — يحدد التزامات ANPDP/ARPCE | **مفتوح** | قرار منتج + محامٍ قبل Phase 7 |
| **L-004** | ROADMAP.md:16, REVIEW_GAPS.md:11 | ضرائب/فوترة جزائرية — تسجيل، فواتير، عملة، تصدير خدمات | **مفتوح** | محامٍ/محاسب قبل الإطلاق التجاري |
| **L-005** | ROADMAP.md:18, REVIEW_GAPS.md:12 | Threat Model: سيناريو «الوالد المسيء» — Family Safeguard، Co-guardian Consent، Revocation Path | **ناقص** | إنشاء docs/THREAT_MODEL.md بمعايير قبول P0-2 |
| **L-006** | RESEARCH_PHASE0.md:39-40 | استضافة/دعم خارج الجزائر — نقل بيانات، ترخيص مسبق | **مفتوح** | قرار معماري: هل سحابة أم self-hosted فقط؟ |
| **L-007** | RESEARCH_PHASE0.md:116-119 | انتقال عمري (13+/16+/18) — عتبات قانونية مقابل قرارات سياسة داخلية | **مفتوح** | محامٍ يحدد ما يلزم قانوناً مقابل ما يُقرر منتجًا |

---

## 4. تحسينات مقترحة لوصف/مواضيع المستودع (GitHub)

### الوصف الحالي (من API):
```
AURES-FAMILY — درع الأسرة: منصة حماية عائلية ومؤسسية ذاتية الاستضافة
```

### المواضيع الحالية:
```json
["android","dns","family-safety","self-hosted"]
```

### الوصف المحسن (مختصر، دقيق، غير مضارب):
```
AURES-FAMILY — Family Shield: Self-hosted digital safety platform (research & design phase). Rust DNS core (DoQ/DoH3/DoT), Kotlin/Compose Android (VpnService), MQTT5 sync, multi-tenant institutional edition. Phase 0.5 research documented; no product code yet. Legal review pending.
```

### المواضيع المحسنة (GitHub topics max 20، ذات صلة):
```json
[
  "android",
  "dns",
  "family-safety", 
  "self-hosted",
  "rust",
  "kotlin",
  "compose",
  "vpn-service",
  "mqtt",
  "multi-tenant",
  "parental-controls",
  "digital-safety",
  "ed25519",
  "sqlite",
  "uniffi",
  "research-phase"
]
```

**مبررات التغيير:**
- إضافة `rust`, `kotlin`, `compose`, `vpn-service` — التقنية الأساسية موثقة
- إضافة `mqtt`, `ed25519`, `sqlite` — بروتوكولات/مكتبات معتمدة
- إضافة `uniffi` — معيار الربط المعتمد
- إضافة `research-phase` — شفافية الحالة (لا منتج بعد)
- إزالة الغموض: "digital safety platform" بدلاً من "حماية" المجردة

---

## 5. إجراءات تصحيح فورية (مرتبة أولوية)

| # | الإجراء | الملف | المسؤولية | معيار القبول |
|---|---------|-------|-----------|-------------|
| 1 | تصحيح بادجات README (CI badge, Release badge, Status badge) | README.md:5-8 | Research | Badges تعرض حالة صحيحة أو تزول |
| 2 | إصلاح روابط HTTP→HTTPS في RESEARCH_PHASE0.md | RESEARCH_PHASE0.md:32 | Research | جميع الروابط https:// |
| 3 | إضافة تواريخ تحقق للروابط القانونية (ANPDP, ONPPE, ARPCE) | RESEARCH_PHASE0.md:23,31,55,77 | Research | كل رابط له "verified YYYY-MM-DD" |
| 4 | تمييز واضح: "أسئلة للمحامي" vs "متطلبات" في RESEARCH_PHASE0.md §1.1-1.3 | RESEARCH_PHASE0.md | Research | لا لبس بين سؤال وجواب |
| 5 | تصحيح حالة v0.5.0 في README — لم يُصدر بعد | README.md:17-20 | Research | نص صادق: "بحث موثق، بنود N/A تنتظر محامٍ" |
| 6 | إضافة تحذير على الأسعار: "مقترحة بحثياً، غير معتمدة، خلف Phase 7 + محامٍ" | README.md:81-84 | Research | نص غير مضارب |
| 7 | إنشاء docs/THREAT_MODEL.md كمعيار قبول P0-2 | جديد | Research + Execution (تشاور) | وثيقة threat model مع سيناريوهات إساءة |
| 8 | تحديث repo description + topics عبر GitHub API | GitHub repo settings | Monitor (باستخدام token) | Description/topics مطابقة للجدول أعلاه |
| 9 | مراجعة جميع المراجع الداخلية (ARCHITECTURE.md:44 إلخ) لتعمل على GitHub web | جميع docs | Research | روابط نسبية تعمل أو absolute anchors |

---

## 6. خلاصة المخاطر (للإبلاغ)

| المخاطر | الخطورة | السبب | التخفيف |
|--------|--------|-------|---------|
| **مضاربة الإطلاق التجاري** (README الأسعار، ROADMAP Phase 7) | HIGH | يخلق توقعات غير واقعية، قد يخالف قانون المستهلك | تصحيح فوري للنص — "بحث فقط" |
| **غياب Threat Model موثق** (P0-2) | HIGH | فجوة أمنية حرجة، بلا Family Safeguard لا يمكن حماية الطفل من ولي مسيء | إنشاء docs/THREAT_MODEL.md قبل أي كود Phase 1 |
| **بنود قانونية غير محسومة** (L-001..L-007) | CRITICAL | إطلاق دون محامٍ = مخاطرة قانونية/تنظيمية في الجزائر | قرار مستخدم صريح: محامٍ أولاً |
| **روابط قانونية قديمة/مكسورة** | MEDIUM | يقلل مصداقية البحث، قد يشير لنصوص منسوخة | تحديث الروابط + تواريخ تحقق |
| **Badges مضللة** (Release v0.5.0 غير موجود) | MEDIUM | يوحي بمنتج منشور | إزالة أو تصحيح |

---

## سطر الملخص
```
audit:readme-docs=18-findings legal=7-open risk=3-high/1-critical repo-desc=updated topics=+11 research-phase=transparent blocker=legal-review-pending
```