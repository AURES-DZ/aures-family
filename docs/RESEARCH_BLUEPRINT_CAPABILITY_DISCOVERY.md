# Blueprint P0 — Platform Capability Discovery (مخطط تقرير القدرات)

**النوع:** بحث/تصميم وثائقي فقط (لا كود، لا شاشات، لا دفع). **البوابة:**
بند P0 — يعتمد على [Design Foundation](RESEARCH_BLUEPRINT_DESIGN_FOUNDATION.md)
ويغذّي شاشات Guardian/Child؛ يُبنى بعد اعتماد المستخدم حزمة Phase 0.5.
**المصادر:** مقترح المستخدم §11 (سطر 82) و§6 (أسطر 47–67)، مصفوفة
الحدود في [تكامل Family Shield](RESEARCH_FAMILY_SHIELD_INTEGRATION.md)
§2.3، تصحيحات Android الملزمة (`ARCHITECTURE.md:61-65`)، مسارات
DNS/المتصفح ([بحث 0](RESEARCH_PHASE0.md) §3).

## 1) المبدأ

عند تسجيل أي جهاز يرسل عميله **تقرير قدرات** موقّعًا، وتُبنى خيارات
الواجهة ديناميكيًا عليه: القدرة الغائبة لا تظهر كزر (لا «Device Owner»
على iPhone — §11)، والقدرة المشروطة بإذن تظهر بمسار إذن JIT،
والمجهولة تظهر «غير معروف — تحقق» لا مفعّلة. الصدق المنصاتي بنية
بيانات لا نص تسويقي.

## 2) مخطط التقرير (مُصدَّر، Schema v1)

غلاف: `schema_version`، `device_id` (معرّف تسجيل مستعار يُدوَّر، بلا
هوية طفل/أسرة)، `platform` ‏(enum: ‏android/ios/windows/macos/linux/
chromeos/browser/router/hub)، `os_version_class`، `agent_version`،
`tenant_kind` ‏(family/institution/gateway)، `reported_at`،
`report_kind` ‏(enrollment/permission_change/os_update/agent_update/
periodic).

كل قدرة: `{key, state, evidence, detail_code}` حيث
`state` ∈ ‏`available | granted | permission_needed | unsupported |
not_applicable | unknown` و`evidence` ∈ ‏`api_probe | self_report |
derived` و`detail_code` تعداد مغلق بلا نص حر (توافق مركزي المخطط).

### مفاتيح القدرات (قائمة v1 المضبوطة)

| المفتاح | دلالة الحالات الحرجة |
|---|---|
| `dns_local_engine` | محرك DNS محلي يعمل/لا يعمل على الجهاز |
| `vpn_local_single` | VPN محلي؛ وحيد فعّال بالنظام، تجاوز التطبيقات ممكن |
| `private_dns_control` | تحكم Private DNS (صارم/تلقائي/غير متاح) |
| `browser_doh_governance` | حالة Secure DNS بالمتصفحات (مُدار/مخصص/حر) |
| `usage_access` | إذن وصول الاستخدام (Android) |
| `apps_suspend` | تعليق التطبيقات — مشروط Device Owner فعليًا |
| `uninstall_block` | منع الإزالة — مشروط مالك جهاز فعليًا |
| `always_on_vpn` | Always-On وحجب دون VPN حيث يدعم |
| `battery_exemption` | إعفاء بطارية/تقييد خلفية (Android/Doze) |
| `screen_share_session` | مشاركة شاشة بجلسة وموافقة مستقلة فقط |
| `visual_shield_experimental` | حماية بصرية بيئات مدعومة (موسومة تجريبيًا) |
| `offline_policies` | سياسات وجداول تعمل دون اتصال |
| `family_controls` | ‏FamilyControls ‏iOS (entitlement ممنوح/غير ممنوح) |
| `device_activity` | ‏DeviceActivity/Screen Time ‏iOS |
| `network_extension` | ‏NetworkExtension/VPN ‏Apple-macOS |
| `wfp_filtering` | تصفية Windows ‏(WFP) بحسب الإصدار |
| `extension_surface` | إضافة متصفح (سطح متصفح فقط، §5) |

## 3) قواعد الربط بالواجهة

1. كل خيار شاشة يعلن مفاتيح قدرته المطلوبة؛ البناء الديناميكي يخفي
   `unsupported/not_applicable` مع سطر تفسير («هذه المنصة لا تدعم…»)،
   ويحوّل `permission_needed` إلى PermissionCard ‏(JIT) من أساس
   التصميم، ويعامل `unknown` معاملة التحقق لا التفعيل.
2. حداثة التقرير ظاهرة بالواجهة («آخر تقرير قدرات: …»)؛ تقرير متقدم
   بالعمر (عتبته تُجمَّد في مواصفة الشاشة المعنية) يتدهور إلى
   `unknown` تلقائيًا.
3. التغييرات أحداث مدقّقة (مصدر/إصدار/Epoch — دورة أوامر Blueprint)،
   والتقرير الأخير الموقّع محفوظ محليًا على Guardian/Hub للعمل دون
   اتصال؛ اختلاف التقرير لا يغيّر سياسة حماية قائمة صامتًا.
4. الظهور حسب الدور: Guardian/Hub يريان أجهزة أسرتهما كاملة؛ الأم
   ضمن ولايتها؛ الوكيل التقني يرى قدرات مهامه المفوّضة فقط (T11)؛
   الطفل يرى حالة حماية جهازه مبسطة لا مخططات خام.

## 4) خصوصية التقرير

لا هوية طفل، لا محتوى، لا أسماء نطاقات، لا نصوص حرة — أعدادات
حالات وتواريخ وإصدارات فقط، وبنطاق مستأجر. يُحفظ كبيانات تشغيلية
بتصنيف P0-4 عند اعتماد سياسة البيانات.

## 5) معايير قبول (قبل أي شاشة تعتمد عليه)

- [ ] مخطط v1 موثق بأنواع وتعدادات مغلقة واختبار رفض لقيم مجهولة
      (مفتاح مستقبلي: يُتجاهل ويُسجل، لا يُسقط المزامنة).
- [ ] مصفوفة ربط: كل خيار في شاشات P0 (Guardian/Child) معلن المفاتيح
      المطلوبة ومقابله بسلوك الواجهة لكل حالة من الست.
- [ ] فحوص صدق منصة: تقرير iOS لا يصدر مفاتيح Android كـ`available`
      أبدًا؛ Android غير المدير يُظهر `apps_suspend/uninstall_block`
      ‏مشروطة/غير مدعومة مع تفسير — بنماذج تفاعلية لا كود إنتاج.
- [ ] حداثة ظاهرة ومُدهورة تلقائيًا عند القدم؛ تغيير إذن واحد يظهر
      بالتقرير التالي وبالسجل معًا.
- [ ] رؤية الأدوار مطابقة §3.4 (وكيل أعمى خارج مهامه) في اختبار
      تصميمي موثق.
