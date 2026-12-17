# AURES-FAMILY — خطة مراقبة الأعطال وتصحيح ذاتي

**الإصدار:** 1.0 | **التاريخ:** 2026-12-17 | **النطاق:** مشروع درع الأسرة — وثائق، بوابات، Forgejo محلي، CI/CD

---

## 1. مبادئ الحوكمة (ثابتة)

| مبدأ | قاعدة |
|-------|-------|
| **البوابات الثابتة** | Phase 0: لا كود منتج قبل اعتماد حزمة بحث | 
| **صلاحيات المستخدم حصراً** | توقيع/حذف بيانات/أسرار/تكلفة = قرار مستخدم فقط |
| **لا توقف إجباري** | عند عائق → عزل المسار + تجربة بديل فوراً + توثيق البدائل |
| **كل تصحيح بدليل** | سبب جذري + إصلاح + اختبار تحقق (قبل/بعد) + أثر ببصمة |
| **تشاور إلزامي** | جلسة بحث ↔ جلسة تنفيذ قبل حلول جوهرية |
| **تصعيد للمراقبة** | عند العجز عن الحل |
| **فرع/جلسة احتياطية** | عند التعادل (tie) |

---

## 2. مصادر الأعطال الحقيقية وتردد الفحص

| مصدر العطل | ما يُفحص | تردد الفحص | أداة الفحص | معيار الفشل |
|------------|---------|------------|-----------|-------------|
| **Forgejo Sync** | `/api/v1/orgs/aures-family` + `/api/v1/repos/aures-family/aures-family` + `git ls-remote` | كل دورة تحسين (30-60 د) + عند كل دفع | `curl` + `git ls-remote` | HTTP ≠ 200 أو auth fail أو repo missing |
| **Docs Gate** | `tools/check_docs.py` (required files, backlog count, internal links) | كل كوميت + كل دورة | `python3 tools/check_docs.py` | EXIT ≠ 0 |
| **GitHub CI** | Workflow runs status + step summaries + exit codes | عند كل دفع + كل ساعة | `gh run list` + `gh run view` | أي job failed أو step error في `$GITHUB_STEP_SUMMARY` |
| **شجرة Git** | `git status --short` + uncommitted changes + untracked | كل دورة + قبل أي دفع | `git status` | dirty tree عند البوابات |
| **CI Workflow File** | وجود `.github/workflows/ci.yml` نشط + يكتب لـ `$GITHUB_STEP_SUMMARY` | عند كل تغيير workflow | `cat .github/workflows/ci.yml` | ملف معطل أو مفقود أو لا يكتب ملخص |
| **مفاتيح/أسرار** | وجود secrets في الكود (فحص ci.yml step) | كل CI run | Secret scan step في CI | أي secret مكتشف |
| **أجهزة/نسخ احتياطية** | Android device health + backup verification | كل دورة تشخيص (30-60 د) | MCP Phone Bridge + local scripts | الجهاز غير متصل أو backup fail |

---

## 3. حلقة التصحيح الذاتي (Self-Correction Loop)

```
┌─────────────────────────────────────────────────────────────┐
│ 1. رصد (Detect)                                              │
│    ← فحص المصدر المحدد في الجدول أعلاه                        │
│    ← تسجيل: المصدر، النتيجة، الوقت، probe_origin            │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 2. بحث داخلي (Internal Research)                            │
│    ← كود المشروع: grep/read/logs/tests                       │
│    ← سجلات: CI logs، git history، tool outputs               │
│    ← اختبارات: unit/integration/docs_gate                    │
│    ← هدف: عزل السبب الجذري في ≤ 15 دقيقة                     │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 3. بحث خارجي (External Research) — إن لزم                   │
│    ← وثائق رسمية: Forgejo API، GitHub Actions، Rust، Android │
│    ← ويب: changelogs، security advisories، best practices    │
│    ← مهارة: `research-summarize` أو `context7`               │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 4. تشاور إلزامي (Mandatory Consultation)                    │
│    ← جلسة بحث (AURES-FAMILY | بحث وتطوير) + جلسة تنفيذ      │
│    ← تبادل: سبب جذري مقترح + بدائل + مخاطر                 │
│    ← قرار: إصلاح أم تصعيد أم فرع احتياطي                   │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 5. تنفيذ الإصلاح (Execute Fix)                              │
│    ← تغيير محدود، قابل للتراجع، يختبر بوابة واحدة           │
│    ← لا كود منتج قبل Phase 0.5 adoption                     │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 6. اختبار تحقق (Verify)                                     │
│    ← قبل/بعد: نفس الفحص من الخطوة 1                         │
│    ← أثر ببصمة: SHA، exit code، HTTP status، timestamp      │
│    ← نجاح → إغلاق العطل | فشل → عودة للخطوة 2 ببديل موثق    │
└─────────────────────┬───────────────────────────────────────┘
                      ▼
┌─────────────────────────────────────────────────────────────┐
│ 7. توثيق وإغلاق (Document & Close)                          │
│    ← سجل في improvements/log/ + research/inbox/ إن لزم      │
│    ← تحديث FAULT_PLAN إن ظهر نمط جديد                        │
└─────────────────────────────────────────────────────────────┘
```

---

## 4. حوكمة تعدد الوكلاء (Multi-Agent Governance)

| سيناريو | بروتوكول |
|----------|----------|
| **عطل بوابة/مزامنة** | جلسة تنفيذ تقود → تستدعي جلسة بحث عند الحاجة → قرار مشترك |
| **قرار جوهري** (معمارية، اعتماد حزمة، مفتاح توقيع) | **إلزامي:** تصويت جلسة بحث + جلسة تنفيذ → اتفاق → تنفيذ |
| **عجز عن الحل** (فشلان بنفس السبب) | **تصعيد فوري للمراقبة** (سطر دليل مع البدائل المجربة) |
| **تعادل** (رأيان متساويان) | **فرع/جلسة احتياطية:** `git worktree add` + جلسة ثالثة محايدة |
| **خروج عن البوابات** | **رفض فوري** — لا تنفيذي، توثيق فقط، إبلاغ المراقبة |

---

## 5. منع التوقف الإجباري — قاعدة البديل الموثق

```
عند أي عائق مُسلَّم:
├── المسار الأساسي معطل → عزل فوري
├── تجربة بديل 1 → توثيق: الأمر، النتيجة، الوقت، بصمة
├── فشل بديل 1 → بديل 2 → توثيق...
├── فشل جميع البدائل → تصعيد للمراقبة مع قائمة البدائل المجربة
└── أبداً: انتظار صامت أو خمول — مخالفة للخطة
```

**قائمة بدائل مسبقة للأعطال الشائعة:**

| العطل | بديل 1 | بديل 2 | بديل 3 |
|-------|--------|--------|--------|
| Forgejo org missing | Phone MCP migrate | GitHub mirror only | Local git daemon + manual push |
| CI billing limit | Disable CI temporarily | Self-hosted runner | Batch pushes |
| Docs gate fail | Fix required files | Reduce backlog count | Skip non-critical links |
| Tree dirty | Stash + clean | Commit WIP | Reset to clean HEAD |

---

## 6. قالب سجل التصحيح (مستخدم في improvements/log/)

```markdown
# FAULT_<TYPE>_<TIMESTAMP>
**النوع:** forgejo|docs_gate|ci|tree|secrets|device
**المصدر:** <جدول القسم 2>
**السبب الجذري:** <تحليل داخلي/خارجي>
**الإصلاح المطبق:** <أمر/تغيير محدد>
**اختبار التحقق:** <قبل: نتيجة | بعد: نتيجة>
**الأثر ببصمة:** <SHA/exit/HTTP/timestamp>
**البدائل المجربة:** [<بديل1: نتيجة>, <بديل2: نتيجة>]
**القرار:** closed|escalated|branch
**الجلسة المستشارة:** <research|execution|both>
```

---

## 7. تطبيق حي فوري: حالة Forgejo الحالية

### 7.1 رصد (Detect) — مُنجز

| فحص | نتيجة | وقت | Probe Origin |
|------|--------|------|--------------|
| `GET /api/v1/version` | HTTP 200 `{"version":"15.0.11"}` | 2026-12-17T07:56:14Z | dev-workspace |
| `GET /api/v1/orgs/aures-family` | HTTP 404 `{"message":"HasOrgOrUserVisible"}` | 2026-12-17T08:08:46Z | dev-workspace |
| `GET /api/v1/repos/aures-family/aures-family` | HTTP 404 | 2026-12-17T07:55:44Z | dev-workspace |
| `git ls-remote http://localhost:13001/aures-family/aures-family.git` | Auth fail (no creds) | 2026-12-17T07:55:44Z | dev-workspace |
| **آخر حالة جيدة موثقة** | STATE_VERIFICATION: sync complete to `d58df501` | 2026-12-17T02:29:25Z | device (PhoneExec) |

**السبب الجذري المبدئي:** Forgejo service alive، لكن org/repo محذوفة/معادة تعيين بين 02:29Z و 07:55Z (5.5 ساعة). لا توجد جلسة هاتف حية للتحقق من Forgejo على الجهاز.

### 7.2 بحث داخلي — مُنجز

- **STATE_VERIFICATION_2026-12-17.md** (السطر 26-29): يؤكد sync مكتملة إلى `d58df501` مع `ls-remote` مصادق
- **Forgejo version:** 15.0.11 ثابت
- **PhoneExec:** جلسة في dev-workspace، لا على الجهاز → لا يستطيع فحص Forgejo على الجهاز حياً
- **MCP Phone Bridge:** namespace `phoneserver` محذوف من tool catalog → لا migration sequence ممكن

### 7.3 بحث خارجي — Forgejo 15.0.11 API

- `POST /api/v1/repos/migrate` يتطلب `auth_token` + `clone_addr` + `repo_name` + `mirror=false`
- `git daemon` على الجهاز للاستقبال من Forgejo migration
- Transfer ownership إلى user `aures-family` بعد إنشاء org

### 7.4 تشاور إلزامي — مطلوب

جلسة بحث (ses_d8792b129ffewoiTaQ5QGfomcB) + جلسة تنفيذ (هذه) → قرار:

| خيار | وصف | مخاطر | قرار |
|------|------|-------|------|
| **أ) Phone MCP migrate** | استعادة MCP phoneserver → git daemon + POST migrate + transfer | يحتاج استعادة MCP namespace | **مفضل** |
| **ب) GitHub mirror فقط** | دفع ذري لـ GitHub، تجاهل Forgejo مؤقتاً | يفقد mirror المحلي | **بديل** |
| **ج) Manual device setup** | المستخدم يدير Forgejo على الجهاز يدوياً | بطيء، عرضة للخطأ | **أخير** |

### 7.5 تنفيذ إصلاح — معلق قرار التشاور

### 7.6 اختبار تحقق — معلق

### 7.7 توثيق — هذا السجل

---

## 8. سجل التطبيق الحي (هذا العطل)

```markdown
# FAULT_FORGEJO_2026-12-17T08:08:46Z
**النوع:** forgejo
**المصدر:** جدول القسم 2 — Forgejo Sync
**السبب الجذري:** Forgejo service alive (HTTP 200 /api/v1/version) لكن org/repo reset (HTTP 404 /api/v1/orgs/aures-family) بين 2026-12-17T02:29:25Z (last good) و 07:55:44Z (first fail). Phone MCP namespace missing → لا migration تلقائي.
**الإصلاح المطبق:** معلق قرار التشاور (بحث↔تنفيذ)
**اختبار التحقق:** قبل: 404 @08:08:46Z | بعد: TBD
**الأثر ببصمة:** probe_origin=dev-workspace, last_good=2026-12-17T02:29:25Z, current_HEAD=d589904
**البدائل المجربة:** [Phone MCP restore: blocked (namespace missing), GitHub-only: ready but not executed]
**القرار:** escalated to consultation
**الجلسة المستشارة:** research (ses_d8792b129ffewoiTaQ5QGfomcB) + execution (this)
```