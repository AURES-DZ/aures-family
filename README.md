# AURES-FAMILY — درع الأسرة

**FAMILY SHIELD · SELF-HOSTED DIGITAL SAFETY PLATFORM**

[![CI](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml/badge.svg)](https://github.com/AURES-DZ/aures-family/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/AURES-DZ/aures-family)](https://github.com/AURES-DZ/aures-family/releases/latest)
[![License](https://img.shields.io/badge/license-all--rights--reserved-blue)](LICENSE)

منصة حماية عائلية ومؤسسية ذاتية الاستضافة، بلا خادم سحابي إلزامي — إدارة الأسرة، وكيل حماية على جهاز الطفل، DNS مشفر، ذكاء محلي، وخادم مزامنة/تعافٍ محلي.

## المتطلبات

- **Rust** 1.80+ (DNS/Network core)
- **Android SDK** 34+ / **Kotlin** 2.0+ (Family Child Agent)
- **Node.js** 20+ / **TypeScript** 5.5+ (Institution Shield web)
- **SQLite** 3.45+ (WAL mode)
- **Docker** 24+ (اختياري: Family Hub container)

## التثبيت

```bash
# لا ثنائيات منشورة بعد — راجع قسم التحقق/المراجعة أدناه
```

## الإعداد

| المفتاح | الغرض | مثال |
|---------|--------|-------|
| `AURES_DB_PATH` | مسار قاعدة بيانات SQLite | `/var/lib/aures/family.db` |
| `AURES_DNS_BIND` | عنوان DNS للاستماع | `0.0.0.0:53` |
| `AURES_MQTT_BROKER` | وسيط MQTT للمزامنة | `mqtts://hub.local:8883` |
| `AURES_TENANT_KEY` | مفتاح المستأجر (مُولَّد) | `aures_tnt_...` |

> الأسرار (مفاتيح TLS، توكنات MQTT، مفاتيح التوقيع) تُدار خارج المستودع — راجع `docs/ARCHITECTURE.md` (حدود الأمان).

## بداية سريعة (تحقق/مراجعة)

```bash
# استنساخ والتحقق من الحالة الموثقة
git clone https://github.com/AURES-DZ/aures-family.git
cd aures-family

# بوابة الوثائق المحلية
python3 tools/check_docs.py
# → required files: 7, backlog items: 108, result: PASSED

# آخر إصدار موثق
git tag -l "v0.*" | sort -V | tail -1
# → v0.6.0
```

## ماذا يفعل

ستة منتجات متكاملة: **Family Guardian** (إدارة الأسرة/الصلاحيات)، **Family Child Agent** (حماية جهاز الطفل)، **Family DNS** (DNS مشفر ذاتي الاستضافة)، **Family Intelligence** (ذكاء محلي/تحليل مخاطر)، **Institution Shield** (مدارس/أجهزة مشتركة)، **Family Hub** (مزامنة/نسخ احتياطي/تعافٍ محلي). التفاصيل في `docs/ARCHITECTURE.md`.

## الوثائق

| القسم | الملفات |
|---------|---------|
| **الأساسيات** | `ROADMAP.md`، `ARCHITECTURE.md`، `BACKLOG.md`، `REVIEW_GAPS.md`، `STRUCTURE.md`، `AGENTS.md` |
| **بحث Phase 0–0.5** | `RESEARCH_PHASE0.md`، `RESEARCH_EXECUTION_INPUTS.md`، `RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md`، `RESEARCH_PHASE05_COMPLETION.md`، `RESEARCH_PHASE05_GATE_ACCEPTANCE.md`، `RESEARCH_PAIR_CYCLE_ANALYSIS.md`، `RESEARCH_FAMILY_SHIELD_INTEGRATION.md`، `RESEARCH_APPENDIX_LEGAL_THREAT.md` |
| **Blueprint (19 مواصفة)** | `RESEARCH_BLUEPRINT_*.md` (19 ملفًا) |
| **دورات التحسين** | `RESEARCH_FRONT6_TECH_SCAN_CYCLE1.md`، `RESEARCH_FRONT6_CHECKOUT_EVAL.md`، `RESEARCH_FRONT7_SECURITY_CYCLE1.md`، `RESEARCH_FRONT7_FORGEJO_HYGIENE.md`، `RESEARCH_FRONT8_APP_DESIGN.md` |
| **إعداد ونماذج** | `FORGEJO_LOCAL_SETUP.md`، `REPO_MODEL.md`، `RELEASE_MANIFEST.md`، `AUDIT_REPORT_2026-12-17.md`، `AURES_FAULT_PROTOCOL.md`، `INDEX.md`، `FAULT_PLAN.md`، `STATE_VERIFICATION_2026-12-17.md` |

فهرس تلقائي كامل: [`docs/INDEX.md`](docs/INDEX.md) (37 ملفًا).

## الاختبار

```bash
# بوابة الوثائق (CI)
python3 tools/check_docs.py

# لا منتج/ثنائيات بعد — الاختبارات الوحدوية والـCI ستضاف مع Phase 1
```

## الحالة

حزمة بحث وتصميم **Phase 0.5 مغلقة بحثيًا** وموثقة في [`v0.5.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.5.0)؛ الإصدار الموثق الحالي [`v0.6.0`](https://github.com/AURES-DZ/aures-family/releases/tag/v0.6.0) (وثائق فقط، لا ثنائيات). قرار التنفيذ بيد المستخدم؛ بنود قانونية بانتظار محامٍ. راجع `docs/RESEARCH_PHASE05_GATE_ACCEPTANCE.md` لمعايير قبول بوابة 0.5، و`docs/STATE_VERIFICATION_2026-12-17.md` لتحقق Git/CI/Forgejo/MCP.

## الترقية

لا ترقية متاحة بعد — لا إصدارات منتج منشورة. عند النشر، ستتبع `RELEASE_MANIFEST.md` و`CHANGELOG.md`.

## المساهمة

راجع [`CONTRIBUTING.md`](CONTRIBUTING.md) — مصدر الحقيقة للـCI هو `.github/workflows/ci.yml` (Docs Gate + Secret Scan).

## الأمان

راجع [`SECURITY.md`](SECURITY.md) عند إنشائه — حاليًا: `docs/ARCHITECTURE.md` (حدود الأمان) و`docs/RESEARCH_APPENDIX_LEGAL_THREAT.md` (ملحق التهديدات).

## الترخيص

جميع الحقوق محفوظة — راجع [`LICENSE`](LICENSE) للإشعارات الكاملة.

---

**AURES-FAMILY** — درع الأسرة. وثائق وبحث أولًا؛ لا ادعاء بلا دليل.