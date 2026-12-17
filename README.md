# AURES-FAMILY — درع الأسرة

**FAMILY SHIELD · SELF-HOSTED DIGITAL SAFETY PLATFORM**

[![CI](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml/badge.svg)](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml)
[![Release v0.5.0](https://img.shields.io/github/v/release/AURES-DZ/aures-family)](https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0)
[![License](https://img.shields.io/badge/status-research--closed-blue)]()
[![Docs Gate](https://img.shields.io/badge/docs--gate-PASSED-brightgreen)]()

منصة حماية عائلية ومؤسسية متعددة المستأجرين تجمع: إدارة الأسرة والصلاحيات،
وكيل حماية على جهاز الطفل، محرك DNS عائلي مشفر مستضاف ذاتيًا، ذكاءً محليًا،
إدارة مؤسسات (مدارس/تكوين/أجهزة مشتركة)، وخادمًا محليًا للمزامنة والتعافي.

**الوعد الأساسي:** الحماية تستمر على الجهاز حتى عند غياب الوالدين أو انقطاع
الإنترنت، مع بقاء ملكية القرار والبيانات لدى أصحابها.

> **الحالة بصدق:** حزمة بحث وتصميم Phase 0.5 مغلقة بحثيًا وموثقة في إصدار
> [`v0.5.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0)؛
> قرار التنفيذ وانتقائيات Phase 0.5 بيد المستخدم وحده، وبنود قانونية موسومة
> بانتظار أجوبة محامٍ. لا منتج منشورًا بعد، ولا ثنائيات في هذا المستودع.

| المؤشر | القيمة |
|---|---|
| بوابة الوثائق (CI) | ‏[Docs Gate — ناجحة](https://github.com/AURES-DZ/aures-family/actions/runs/49654930243) |
| الإصدار الموثق الحالي | ‏[`v0.5.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0) |
| بنود النطاق المسجلة | 108 بنود في [`docs/BACKLOG.md`](docs/BACKLOG.md) |
| باكورة الأبحاث | Phase 0/0.5 مغلقة بحثيًا؛ `Blueprint` من 16 مواصفة (انظر خريطة الوثائق) |

## المنتجات الستة

| المنتج | الدور |
|---|---|
| Family Guardian | إدارة الأسرة والصلاحيات والتحكم الأبوي (تطبيق الوالد) |
| Family Child Agent | تطبيق الحماية والإدارة على جهاز الطفل/العضو |
| Family DNS | محرك DNS عائلي مشفر ومستضاف ذاتيًا (Rust) |
| Family Intelligence | ذكاء محلي وتحليل مخاطر ومساعدة في السياسات |
| Institution Shield | إدارة المدارس والمؤسسات والأجهزة المشتركة |
| Family Hub | الخادم المحلي: مزامنة، تدقيق، نسخ احتياطي، تعافٍ |

## مبادئ لا تُكسر

- لا خادم سحابي إلزامي لتشغيل الحماية الأساسية؛ لا يعتمد الطفل على هاتف الأب في كل استعلام.
- عزل تام لبيانات كل أسرة/مؤسسة (Tenant) وصلاحياتها ومفاتيحها.
- واجهة عربية RTL كاملة مع تعدد اللغات؛ خفيفة على الأجهزة المتوسطة.
- شفافية: يعرف كل مستخدم من يتحكم بجهازه وما البيانات التي تُجمع (Trust Center).
- الذكاء مساعد فقط: لا ينفذ سياسة دون تحقق صلاحيات وموافقة صاحب الصلاحية.
- الادعاءات الممنوعة موثقة في `docs/ARCHITECTURE.md` (لا توفر 100%، لا حجب DoH كاملًا...).

## خريطة الوثائق

| الوثيقة | ماذا فيها |
|---|---|
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | الخارطة الكاملة 0–7 وبوابات القبول وترتيب الطوارئ والاستعادة |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | المعمارية والحدود والممنوعات البنيوية |
| [`docs/BACKLOG.md`](docs/BACKLOG.md) | سجل النطاق الكامل (108 بنود) |
| [`docs/REVIEW_GAPS.md`](docs/REVIEW_GAPS.md) | الفجوات النقدية من المراجعة المستقلة (Phase 0.5) |
| [`docs/STRUCTURE.md`](docs/STRUCTURE.md) | الهيكل التنفيذي المقترح للمستودعات |
| [`docs/RESEARCH_PHASE0.md`](docs/RESEARCH_PHASE0.md) | حزمة بحث Phase 0 |
| [`docs/RESEARCH_EXECUTION_INPUTS.md`](docs/RESEARCH_EXECUTION_INPUTS.md) | مدخلات التنفيذ من البحث |
| [`docs/RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md`](docs/RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md) | جاهزية تنفيذ 0.5: بنود قابلة للاختيار ومعايير قبول ونقاط محامٍ محجوبة |
| [`docs/RESEARCH_PAIR_CYCLE_ANALYSIS.md`](docs/RESEARCH_PAIR_CYCLE_ANALYSIS.md) | تحليل الدورة الزوجية: منافسون وديون ومواصفات مرتبة |
| [`docs/FORGEJO_LOCAL_SETUP.md`](docs/FORGEJO_LOCAL_SETUP.md) | سجل الإعداد المحلي والتحويل والدفعات الموثقة |
| [`docs/RELEASE_MANIFEST.md`](docs/RELEASE_MANIFEST.md) | بصمات الشجرة المُصدَرة وسطر دليل الإصدار |

تتضمن الحزمة الكاملة أيضًا ملحق التهديدات/القانوني و16 مواصفة `Blueprint`
(أساس التصميم، الاكتشاف، الشاشات، الحماية، الاسترداد، التوطين §12...) —
تُحفظ نسختها الكاملة في المرآة المحلية Forgejo وتُرفع تباعًا في دفعات موثقة.

## التقنية الأساسية

Rust (DNS/Network) + Kotlin/Jetpack Compose (Android) + JNI/UniFFI،
MQTT 5 over TLS للمزامنة، DoQ/DoH3/DoT للنقل المشفر، SQLite WAL،
Web + TypeScript لوحات المؤسسات. التفاصيل في `docs/ARCHITECTURE.md`.

## خارطة الطريق

المراحل 0–7 وبوابات القبول في `docs/ROADMAP.md` — وانطلاق تجاري ممكن بعد
المرحلة الثالثة. سجل النطاق الكامل (108 بنود) في `docs/BACKLOG.md`.
الفجوات النقدية من المراجعة المستقلة مدمجة كـ Phase 0.5 في `docs/REVIEW_GAPS.md`.

## الأسعار التجريبية (غير نهائية — تحتاج اختبار سوق)

عائلات: مجاني دائمًا (Core) · Plus ‏300 دج/شهر · Pro ‏500 · Ultra ‏800.
مؤسسات: 80–130 دج/جهاز/شهر حسب النطاق. راجع `docs/ROADMAP.md` (المرحلة 7).

---

**AURES-FAMILY** — درع الأسرة. وثائق وبحث أولًا؛ لا ادعاء بلا دليل.

## الملكية الفكرية والرؤية

الكود المصدري في مستودعات منظمة AURES-DZ متاح للاطّلاع والشفافية فقط، وجميع الحقوق محفوظة © لمالك المنظمة. لا يُجيز ظهور الكود أيَّ إذن لاستخدامه أو نسخه أو تعديله أو إعادة توزيعه أو نقله كلياً أو جزئياً، ولا لاشتقاق أعمال منه، دون إذن كتابي مسبق من المالك. هذه السياسة موحدة على جميع مشاريع المنظمة الحالية والمستقبلية (انظر مستودع ‎.github‎ في المنظمة).
