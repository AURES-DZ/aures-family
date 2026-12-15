# المعمارية — Architecture

## المستويات الأربعة (فصل حاسم)

| المستوى | السؤال الذي يجيب عنه |
|---|---|
| Control Plane | من يملك صلاحية تغيير السياسات؟ |
| Data Plane | كيف تُنفذ الحماية والاستعلامات محليًا؟ |
| Management Plane | كيف تُدار الأجهزة والمؤسسات؟ |
| Trust Plane | كيف تُثبت الهوية وتُراجع القرارات وتُسترد الحسابات؟ |

هذا الفصل يمنع أن يؤدي توقف واجهة الأب إلى توقف حماية الأبناء.

## الاستمرارية الرباعية

| المستوى | العقدة | الدور |
|---|---|---|
| 1 Primary | هاتف الأب (أو Hub على Mini PC/NAS) | سياسات، MQTT، تدقيق، DNS Hub، نسخ احتياطي |
| 2 Hot Standby | هاتف الأم | Heartbeat، نسخة قواعد مشفرة، تولي الخدمات المفوضة |
| 3 Local Mesh | Wi-Fi LAN / Wi-Fi Direct / BLE | أوامر ورسائل محدودة محليًا |
| 4 Autonomous | جهاز الطفل | Rust DNS + لقطة سياسات مشفرة موقعة + جداول محلية |

**Authority Lease & Fencing:** لكل فترة قيادة رقم Epoch متزايد؛ كل أمر يحمل
مصدره وإصداره ومعرفًا فريدًا (Idempotency ضد تكرار MQTT QoS 1)؛ عند عودة الأب
تُصالح التغييرات بدل استبدالها؛ لا قائدي كتابة متزامنين لنفس النطاق.
الأم لا تصبح مالكة جديدة عند غياب الأب — تعمل ضمن تفويضها.
تنبيه صدق: لا ضمان استمرارية 100% على Android (بطارية/Doze/شركات مصنعة) —
الهدف استمرارية الحماية المحلية.

## الحسابات والصلاحيات

Tenant لكل أسرة/مؤسسة. الأدوار: Owner (أب)، Deputy Guardian (أم)،
Child/Member، Technical Delegate (نطاق+مدة+قابل للإلغاء الفوري)،
School Admin، Teacher/Supervisor، IT Admin، Organization Owner،
Platform Operator (دعم دون وصول افتراضي لمحتوى الأسرة).
الأب يعتمد التغييرات الدائمة؛ الأم تدير المؤقت ضمن تفويضها وتقترح الدائم.
بطاقة الطفل تعرض دائمًا صاحب السلطة ونطاق أي مفوّض ومدته.
(توسعة مطلوبة في Phase 0.5: Family Graph بدل شجرة صلبة — حضانة/خلافة/تعدد أسر؛ انظر REVIEW_GAPS.)

## المكونات والبروتوكولات (قرارات نهائية)

| المجال | القرار |
|---|---|
| DNS Core / Network | Rust (Trie عكسية + Hash + Bloom اختياري)، Cache يحترم TTL |
| Android | Kotlin + Compose + VpnService؛ JNI/UniFFI للربط |
| المزامنة | MQTT 5 over TLS (QoS 1 + Idempotency) + Signed Snapshots + ACK |
| DNS المشفر | DoQ أساسي، DoH3/DoT احتياطي؛ Pinning؛ IPv4/IPv6 |
| الإدارة | HTTPS |
| التخزين | SQLite WAL (مشفر)، مفاتيح في Android Keystore |
| التوقيع | Ed25519؛ (Phase 0.5: تقييم Hybrid PQ) |
| الخاص | WireGuard اختياري — لا ينشئ Mesh وحده (يحتاج Rendezvous/Relay) |
| الاكتشاف/الإقران | mDNS + QR/NFC/BLE |
| AI محلي | LiteRT/llama.cpp (1.5–3B INT4) + SQLite FTS5 Micro-RAG — مسودة سياسة فقط، تنفيذ بعد تحقق وموافقة |
| المؤسسات | Multi-Tenant؛ Web+TS؛ فصل Personal عن Organization-Owned |

فصل الخصوصية: Personal Device — سيادة الأسرة فوق تفويض المدرسة ولا تجاوز
للحظر الصارم؛ Organization-Owned — عقد المؤسسة المعلن؛ Work Profile للموظف الشخصي.

## إدارة التطبيقات — تصحيحات هندسية ملزمة

- `addDisallowedApplication()` = استثناء من VPN وليس حجب إنترنت — ممنوع استعماله كحجب تطبيق.
- الحجب الشبكي وتعليق التطبيق وإدارة الجهاز عمليات مختلفة: Family Mode (مراقبة + شبكة)
  مقابل Managed Mode بـ Device Owner (`setPackagesSuspended`, `setUninstallBlocked`, Always-on VPN).
- `dpm set-device-owner` مسار إعداد إداري مشروط بأجهزة غير مهيأة، لا زر عام.

## DNS والفلاتر

16 فئة (Adult, Child Safety, Malware, Phishing, Scam, Ads, Trackers, Social,
Streaming, Gaming, Gambling, Proxy&VPN, Encrypted DNS, Safe Search, Educational, Custom).
مصادر: HaGeZi، OISD، StevenBlack، URLhaus + مصادر تصيد — كل مصدر بإصدار/ترخيص/تداخل/
تحديث تفاضلي/تراجع. جودة الفلاتر (False Positives) حالة معروضة لا خفية.
Encrypted Protocol Defense: كشف/تقليل تجاوز DoT/DoQ/DoH وتسرب DNS والأنفاق —
دون وعد بمنع كل DoH (يمكن عبر HTTPS/443). حدود ECH/SNI موثقة: التحليل طبقة ثقة
إضافية وليس فك تشفير.

## الأمان والامتثال

TLS 1.3 + mTLS، منع Replay والأوامر القديمة، إلغاء شهادة الجهاز المفقود فوريًا،
تدقيق Append-only بسلسلة تجزئة ونقاط تحقق موقعة. Google Play: إفصاح بارز عن VPN،
تشفير النفق، إشعار دائم، IsMonitoringTool عند الانطباق، حظر تتبع الزوج/الزوجة
والتجسس الخفي، مشاركة شاشة بموافقة مستقلة لكل جلسة (MediaProjection) — رفض المشاركة
لا يتحول عقوبة. الامتثال القانوني الجزائري (قانون 18-07 إلخ) في Phase 0.5.

## بوابات الجودة (أهداف قياس لا ضمانات)

p95: Cache Hit ≤5ms محليًا · مطابقة القواعد ≤2ms مرجعيًا · أمر تحكم ≤5s على شبكة
اختبار · تنفيذ أثر MQTT مرة واحدة رغم التكرار · Offline: السياسات والجداول تعمل ·
Restore ناجح بفحص سلامة · لا ثغرات حرجة/عالية قبل الإطلاق. تُثبت الأرقام على
أجهزة مرجعية موثقة قبل أي تسويق بها.

## ادعاءات ممنوعة (أخطاء هندسية إن اعتُمدت ضمانات)

توفر 100% · SNI يكشف كل HTTPS · حجب DoH بالكامل · WireGuard=Mesh وحده ·
MQTT QoS1 = تنفيذ مرة واحدة · إغلاق جميع التطبيقات بالقوة · منع إزالة للجميع ·
حجب كل الصور قبل ظهورها · مشاركة شاشة إجبارية · استرداد في 10 ثوانٍ مضمون ·
0.5ms/25MB كمواصفات ثابتة.
