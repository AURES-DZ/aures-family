# AURES-FAMILY — درع الأسرة

**FAMILY SHIELD · SELF-HOSTED DIGITAL SAFETY PLATFORM**

[![CI](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/AURES-DZ/aures-family)](https://github.com/AURES-DZ/aures-family/releases/latest)
[![License](https://img.shields.io/badge/license-all--rights--reserved-blue)](LICENSE)

منصة حماية عائلية ومؤسسية متعددة المستأجرين تجمع: إدارة الأسرة والصلاحيات،
وكيل حماية على جهاز الطفل، محرك DNS عائلي مشفر مستضاف ذاتيًا، ذكاءً محليًا،
إدارة مؤسسات (مدارس/تكوين/أجهزة مشتركة)، وخادمًا محليًا للمزامنة والتعافي.

**الوعد الأساسي:** الحماية تستمر على الجهاز حتى عند غياب الوالدين أو انقطاع
الإنترنت، مع بقاء ملكية القرار والبيانات لدى أصحابها.

> **الحالة بصدق:** حزمة بحث وتصميم Phase 0.5 مغلقة بحثيًا وموثقة تاريخيًا في
> [`v0.5.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0)،
> والإصدار الموثق الحالي [`v0.6.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.6.0)؛
> قرار التنفيذ وانتقائيات Phase 0.5 بيد المستخدم وحده، وبنود قانونية موسومة
> بانتظار أجوبة محامٍ. لا منتج منشورًا بعد، ولا ثنائيات في هذا المستودع.

| المؤشر | القيمة |
|---|---|
| بوابة الوثائق (CI) | [CI — الحالة الحية](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml) |
| الإصدار الموثق الحالي | [`v0.6.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.6.0) |
| بنود النطاق المسجلة | 108 بنود في [`docs/BACKLOG.md`](docs/BACKLOG.md) |
| باكورة الأبحاث | Phase 0/0.5 مغلقة بحثيًا؛ `Blueprint` في 19 مواصفة (انظر خريطة الوثائق) |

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

### الأساسيات
| الوثيقة | ماذا فيها |
|---|---|
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | الخارطة الكاملة 0–7 وبوابات القبول وترتيب الطوارئ والاستعادة |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | المعمارية والحدود والممنوعات البنيوية |
| [`docs/BACKLOG.md`](docs/BACKLOG.md) | سجل النطاق الكامل (108 بنود) |
| [`docs/REVIEW_GAPS.md`](docs/REVIEW_GAPS.md) | الفجوات النقدية من المراجعة المستقلة (Phase 0.5) |
| [`docs/STRUCTURE.md`](docs/STRUCTURE.md) | الهيكل التنفيذي المقترح للمستودعات |
| [`AGENTS.md`](AGENTS.md) | إرشادات الوكلاء، الأدوار، البوابات، سلسلة النماذج |
| [`docs/FAULT_PLAN.md`](docs/FAULT_PLAN.md) | خطة مراقبة الأعطال والتصحيح الذاتي مع تطبيق حي لحالة Forgejo |
| [`docs/STATE_VERIFICATION_2026-12-17.md`](docs/STATE_VERIFICATION_2026-12-17.md) | تحقق الحالة: Git، CI، Forgejo، MCP، الحزم المعتمدة |

### بحث Phase 0–0.5
| الوثيقة | ماذا فيها |
|---|---|
| [`docs/RESEARCH_PHASE0.md`](docs/RESEARCH_PHASE0.md) | حزمة بحث Phase 0 |
| [`docs/RESEARCH_EXECUTION_INPUTS.md`](docs/RESEARCH_EXECUTION_INPUTS.md) | مدخلات التنفيذ من البحث |
| [`docs/RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md`](docs/RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md) | جاهزية تنفيذ 0.5: بنود قابلة للاختيار ومعايير قبول ونقاط محامٍ محجوبة |
| [`docs/RESEARCH_PHASE05_COMPLETION.md`](docs/RESEARCH_PHASE05_COMPLETION.md) | إكمال Phase 0.5: مواصفات معتمدة وقرارات 0.5 |
| [`docs/RESEARCH_PHASE05_GATE_ACCEPTANCE.md`](docs/RESEARCH_PHASE05_GATE_ACCEPTANCE.md) | معايير قبول بوابة 0.5 |
| [`docs/RESEARCH_PAIR_CYCLE_ANALYSIS.md`](docs/RESEARCH_PAIR_CYCLE_ANALYSIS.md) | تحليل الدورة الزوجية: منافسون وديون ومواصفات مرتبة |
| [`docs/RESEARCH_EXECUTION_INPUTS.md`](docs/RESEARCH_EXECUTION_INPUTS.md) | مدخلات التنفيذ من البحث |
| [`docs/RESEARCH_FAMILY_SHIELD_INTEGRATION.md`](docs/RESEARCH_FAMILY_SHIELD_INTEGRATION.md) | تكامل درع الأسرة |
| [`docs/RESEARCH_APPENDIX_LEGAL_THREAT.md`](docs/RESEARCH_APPENDIX_LEGAL_THREAT.md) | ملحق التهديدات/القانوني |

### مواصفات Blueprint (19 مواصفة)
| الوثيقة | المجال |
|---|---|
| [`docs/RESEARCH_BLUEPRINT_DESIGN_FOUNDATION.md`](docs/RESEARCH_BLUEPRINT_DESIGN_FOUNDATION.md) | أساس التصميم |
| [`docs/RESEARCH_BLUEPRINT_CAPABILITY_DISCOVERY.md`](docs/RESEARCH_BLUEPRINT_CAPABILITY_DISCOVERY.md) | اكتشاف القدرات |
| [`docs/RESEARCH_BLUEPRINT_PROTECTION_SCREENS.md`](docs/RESEARCH_BLUEPRINT_PROTECTION_SCREENS.md) | شاشات الحماية |
| [`docs/RESEARCH_BLUEPRINT_DAILY_LIFE.md`](docs/RESEARCH_BLUEPRINT_DAILY_LIFE.md) | الحياة اليومية |
| [`docs/RESEARCH_BLUEPRINT_MEASUREMENT_PROTOCOL.md`](docs/RESEARCH_BLUEPRINT_MEASUREMENT_PROTOCOL.md) | بروتوكول القياس |
| [`docs/RESEARCH_BLUEPRINT_HUB_RECOVERY_TRUST.md`](docs/RESEARCH_BLUEPRINT_HUB_RECOVERY_TRUST.md) | استرداد/ثقة الهاب |
| [`docs/RESEARCH_BLUEPRINT_DELEGATE_INSTITUTION.md`](docs/RESEARCH_BLUEPRINT_DELEGATE_INSTITUTION.md) | تفويض المؤسسة |
| [`docs/RESEARCH_BLUEPRINT_DESKTOP_WEB_EXTENSION.md`](docs/RESEARCH_BLUEPRINT_DESKTOP_WEB_EXTENSION.md) | امتداد سطح المكتب/الويب |
| [`docs/RESEARCH_BLUEPRINT_DEVICE_MIGRATION.md`](docs/RESEARCH_BLUEPRINT_DEVICE_MIGRATION.md) | ترحيل الجهاز |
| [`docs/RESEARCH_BLUEPRINT_GUARDIAN_HOME.md`](docs/RESEARCH_BLUEPRINT_GUARDIAN_HOME.md) | واجهة الوصي |
| [`docs/RESEARCH_BLUEPRINT_MEMBER_CHILD.md`](docs/RESEARCH_BLUEPRINT_MEMBER_CHILD.md) | عضو/طفل |
| [`docs/RESEARCH_BLUEPRINT_MOTHER_PAIRING.md`](docs/RESEARCH_BLUEPRINT_MOTHER_PAIRING.md) | إقران الوالدة |
| [`docs/RESEARCH_BLUEPRINT_POLICY_MARKETPLACE.md`](docs/RESEARCH_BLUEPRINT_POLICY_MARKETPLACE.md) | سوق السياسات |
| [`docs/RESEARCH_BLUEPRINT_POLICY_SIMULATOR.md`](docs/RESEARCH_BLUEPRINT_POLICY_SIMULATOR.md) | محاكي السياسات |
| [`docs/RESEARCH_BLUEPRINT_SMART_TROUBLESHOOTER.md`](docs/RESEARCH_BLUEPRINT_SMART_TROUBLESHOOTER.md) | مستكشف أعطال ذكي |
| [`docs/RESEARCH_BLUEPRINT_LOCALIZATION.md`](docs/RESEARCH_BLUEPRINT_LOCALIZATION.md) | التوطين §12 |
| [`docs/RESEARCH_BLUEPRINT_ACTIVITY_ALERTS.md`](docs/RESEARCH_BLUEPRINT_ACTIVITY_ALERTS.md) | تنبيهات النشاط |
| [`docs/RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md`](docs/RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md) | بوابة الراوتر |
| [`docs/RESEARCH_BLUEPRINT_AI_ASSISTANT.md`](docs/RESEARCH_BLUEPRINT_AI_ASSISTANT.md) | مساعد الذكاء الاصطناعي |

### بحوث دورات التحسين (Front 6–8)
| الوثيقة | الدورة |
|---|---|
| [`docs/RESEARCH_FRONT6_TECH_SCAN_CYCLE1.md`](docs/RESEARCH_FRONT6_TECH_SCAN_CYCLE1.md) | مسح تقني دورة 1 |
| [`docs/RESEARCH_FRONT6_CHECKOUT_EVAL.md`](docs/RESEARCH_FRONT6_CHECKOUT_EVAL.md) | تقييم Checkout |
| [`docs/RESEARCH_FRONT7_SECURITY_CYCLE1.md`](docs/RESEARCH_FRONT7_SECURITY_CYCLE1.md) | أمن دورة 1 |
| [`docs/RESEARCH_FRONT7_FORGEJO_HYGIENE.md`](docs/RESEARCH_FRONT7_FORGEJO_HYGIENE.md) | نظافة Forgejo |
| [`docs/RESEARCH_FRONT8_APP_DESIGN.md`](docs/RESEARCH_FRONT8_APP_DESIGN.md) | تصميم التطبيق |

### إعداد ونماذج
| الوثيقة | ماذا فيها |
|---|---|
| [`docs/FORGEJO_LOCAL_SETUP.md`](docs/FORGEJO_LOCAL_SETUP.md) | سجل الإعداد المحلي والتحويل والدفعات الموثقة (بعض الروابط تاريخية) |
| [`docs/REPO_MODEL.md`](docs/REPO_MODEL.md) | نموذج الريبوَين — **متقادم/تاريخي**: المستودع الحالي عام واحد في AURES-DZ |
| [`docs/RELEASE_MANIFEST.md`](docs/RELEASE_MANIFEST.md) | بصمات الشجرة المُصدَرة وسطر دليل الإصدار |
| [`docs/AUDIT_REPORT_2026-12-17.md`](docs/AUDIT_REPORT_2026-12-17.md) | تقرير تدقيق الواجهة والمحتوى |
| [`docs/AURES_FAULT_PROTOCOL.md`](docs/AURES_FAULT_PROTOCOL.md) | بروتوكول أعطال AURES |
| [`docs/INDEX.md`](docs/INDEX.md) | فهرس وثائق تلقائي |

جميع الروابط أعلاه ملفات موجودة فعليًا في شجرة المستودع (37 ملفًا في `docs/`).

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
