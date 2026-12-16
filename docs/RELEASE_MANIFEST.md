# RELEASE MANIFEST — بصمات الشجرة المُصدَرة

مانيفست بصمات (git blob SHA-1) لشجرة العمل عند توليده — أساس المقارنة
للدفعة المجمّعة الحالية. ملف المانيفست نفسه مستثنى من بصمته الذاتية.

## سطر الدليل

- بوابة الوثائق المحلية: `check_docs PASSED` (7 ملفات مطلوبة، 108 بنود)
- CI السحابي الأحدث: run ‏`49746171467` ‏completed/success على ‏`55fa8669` (خطوات: ‏checkout@11d5960a + ‏Secret scan + ‏Validate)، وقبله ‏`49743203199` على ‏`0b6576f9`
- الإصدار الموثق الحالي: ‏`v0.6.0` (هذه الدفعة الدورية: وثائق فقط، ملاحظات نشر بلا ثنائيات؛ السابق ‏[`v0.5.0`](https://github.com/mecheri-abdellatif-dz/aures-family-dev/releases/tag/v0.5.0))
- مصالحة الشجرتين: شجرة GitHub عند ‏`55fa8669` = شجرة المحلي ‏`bfad592` محتوىً (43 blob، صفر فروق بالاتجاهين بجرد القيادة وبحكم بحث بالسلسلة؛ اختلاف ‏SHA الكوميت وحده بسبب كوميتات API)
- رأس Forgejo المحلي المقابل: ‏`c8430fa2aa47484b73d4f90a02a1fd9c4cd98ee5`؛ مزامنته إلى ‏`bfad592` معلقة ببطاقة توكن MCP بيد المستخدم (**NOT VERIFIED** للمزامنة)
- بند C3: ‏Secret Scanning وحماية الدفع على المستودع العام **معطّلان** (`disabled`) — قرار التفعيل ببطاقة مستخدم، لم يُقلب أي إعداد
- مسح سرية التاريخ قبل الفتح: نظيف (8 كوميتات، صفر قيم سرية)
- لقطات قبل/بعد للصفحة العامة: **NOT VERIFIED** (تعذّر التقاط المتصفح؛ لا ادعاء بصري)

## البصمات

| الملف | git blob SHA-1 | الحجم (بايت) |
|---|---|---|
| `.forgejo/workflows/docs-gate.yml` | `13ea21ae62304a344371d8c035f78cff63bc9eab` | 2825 |
| `.github/workflows/ci.yml` | `f89112cc8c91beaf8d9833280d8edb6a472a06d8` | 2524 |
| `.gitignore` | `fb1aa17f351e61763f30ad3bc7fd4b4d162b54c9` | 112 |
| `AGENTS.md` | `ab46815b3d54cdeffd4c92cadb2c216fcb79576c` | 2549 |
| `README.md` | `b720463a3b22c02786e97b157a312803d8bfd5e5` | 6911 |
| `docs/ARCHITECTURE.md` | `7f60df9ec083f00a9a655e0fe913ef9f6625e834` | 8406 |
| `docs/BACKLOG.md` | `511b045c39740066d0c34c467f2a3b701f0e38c7` | 3442 |
| `docs/FORGEJO_LOCAL_SETUP.md` | `d319b595d4facd3e0475f76968a8a17882b5eec8` | 26365 |
| `docs/REPO_MODEL.md` | `05f1d04a430d32bb91a78a1d2ac3de2d4287be4c` | 2809 |
| `docs/RESEARCH_0.5_EXECUTION_READINESS_ANALYSIS.md` | `b9e128b6d947c36e9be4f798a2a4fbd35cf7fca5` | 7077 |
| `docs/RESEARCH_APPENDIX_LEGAL_THREAT.md` | `9924167e4c361f27e87198efd749f2a0d6dc5e63` | 27883 |
| `docs/RESEARCH_BLUEPRINT_ACTIVITY_ALERTS.md` | `5b71bd3818a8e13b0cd89503a0d84d6bc46c4d88` | 5338 |
| `docs/RESEARCH_BLUEPRINT_AI_ASSISTANT.md` | `0df35ba0134df6662b9ab45b030c9af1fd19136b` | 3999 |
| `docs/RESEARCH_BLUEPRINT_CAPABILITY_DISCOVERY.md` | `5a134e70c196c51ca4c15036fc85e0b43bdfe743` | 6396 |
| `docs/RESEARCH_BLUEPRINT_DAILY_LIFE.md` | `d83f4d3336238a5a4cb40acaf988ccc0073d9eaa` | 4545 |
| `docs/RESEARCH_BLUEPRINT_DELEGATE_INSTITUTION.md` | `f1afe0821bbf165900be061c422ca9fe04c17b41` | 4971 |
| `docs/RESEARCH_BLUEPRINT_DESIGN_FOUNDATION.md` | `50749c6396b36513169b0d4a3c86ca061e121aef` | 5854 |
| `docs/RESEARCH_BLUEPRINT_DESKTOP_WEB_EXTENSION.md` | `1249857e5549a45fd8783b1da27c487e77183d2c` | 4590 |
| `docs/RESEARCH_BLUEPRINT_DEVICE_MIGRATION.md` | `8834b9ecd4eae032a55026929ba4f259d6b0965d` | 9531 |
| `docs/RESEARCH_BLUEPRINT_GUARDIAN_HOME.md` | `542d8923d40d49c2af86bbc394ab67d04cbd6851` | 5883 |
| `docs/RESEARCH_BLUEPRINT_HUB_RECOVERY_TRUST.md` | `42aee646fadf7180ed42385190f28ab94a84880a` | 5545 |
| `docs/RESEARCH_BLUEPRINT_LOCALIZATION.md` | `693eaebe7fa0267da86daecc0411051627e6ef24` | 3809 |
| `docs/RESEARCH_BLUEPRINT_MEASUREMENT_PROTOCOL.md` | `f86717d1433b613aeb0416edd8de1ff91c17105c` | 5117 |
| `docs/RESEARCH_BLUEPRINT_MEMBER_CHILD.md` | `a6798643bd4734b407e2ebb9185e09135e062514` | 6118 |
| `docs/RESEARCH_BLUEPRINT_MOTHER_PAIRING.md` | `d3f11c04bb98e8156f09564eef1e12125dc8bcd3` | 6223 |
| `docs/RESEARCH_BLUEPRINT_POLICY_MARKETPLACE.md` | `ae8e4f1031e8a021b2d37a94186efed337558402` | 4705 |
| `docs/RESEARCH_BLUEPRINT_POLICY_SIMULATOR.md` | `f0296a018c174e102551302d3c185555035943db` | 5796 |
| `docs/RESEARCH_BLUEPRINT_PROTECTION_SCREENS.md` | `a0e33c6b1e7edf94a2a8845c4af696532934e196` | 4826 |
| `docs/RESEARCH_BLUEPRINT_ROUTER_GATEWAY.md` | `4864d0098302907abf91cd401aa276adc9231ef8` | 3859 |
| `docs/RESEARCH_BLUEPRINT_SMART_TROUBLESHOOTER.md` | `8b5bf28d1e1cf57277a669b4159d41cb5447c667` | 8267 |
| `docs/RESEARCH_EXECUTION_INPUTS.md` | `35e5937613dc5865e29afdcc0b3e2d4fca84b28b` | 18531 |
| `docs/RESEARCH_FAMILY_SHIELD_INTEGRATION.md` | `2c52882841ed53f80a610deddcef073c36a2e731` | 15935 |
| `docs/RESEARCH_FRONT6_CHECKOUT_EVAL.md` | `42ad877262ed8676d010b1a8854761dc0eca42ec` | 4133 |
| `docs/RESEARCH_FRONT6_TECH_SCAN_CYCLE1.md` | `28741718e3b381d0547dbda9a28e22fe1449765d` | 5722 |
| `docs/RESEARCH_FRONT7_FORGEJO_HYGIENE.md` | `a9a40cf713e6b9fdb53ae91dfebc5eedf108ea84` | 5160 |
| `docs/RESEARCH_FRONT7_SECURITY_CYCLE1.md` | `9a67aa952ccf6f1774cf299e9a4c713bbd301645` | 7419 |
| `docs/RESEARCH_FRONT8_APP_DESIGN.md` | `b8741b40a3ba80af1aa61e94deb17cffe193efb5` | 12621 |
| `docs/RESEARCH_PAIR_CYCLE_ANALYSIS.md` | `9c70c9644169a88db3508e391e3a9f2748dd02fa` | 7534 |
| `docs/RESEARCH_PHASE0.md` | `b9b6c6daad05afb2f497ae547a8d7fc3ab62b38b` | 25804 |
| `docs/RESEARCH_PHASE05_COMPLETION.md` | `6aa8ddf211c49fb1967fd98d7f17c952ebb8bc05` | 18439 |
| `docs/RESEARCH_PHASE05_GATE_ACCEPTANCE.md` | `ea9647d6435670dfa6eb4ae3349171dcd1c21d8c` | 20519 |
| `docs/REVIEW_GAPS.md` | `b341c6577cefdda13864b31ad4434dfe4e0d4ba9` | 2336 |
| `docs/ROADMAP.md` | `568978ae7559417ceec2861f8e2344972fe0a748` | 15606 |
| `docs/STRUCTURE.md` | `86c10d44462b0169bb4146d2f8b1aec299ab75fd` | 15144 |
| `tools/check_docs.py` | `0276ecb72442b0d06b4a9e770b1d84078affddad` | 3266 |

التراجع يكون بالوسم السابق (`v0.5.0`) عند أي انحراف. لا ثنائيات في هذا الإصدار.
