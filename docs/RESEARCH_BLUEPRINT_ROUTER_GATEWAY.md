# Blueprint P3 — راوتر/Gateway وحماية الشبكة بلا Agent

**النوع:** بحث/تصميم وثائقي فقط (لا كود، لا شاشات، لا دفع). **البوابة:**
بند P3 — منتج مستقبلي مستقل (§6.8) يُرقّى لمرحلة بقرار اعتماد، ولا
يُبنى ضمن Phase 1–3 الحالية، وبعد اعتماد حزمة Phase 0.5. **المصادر:**
مقترح المستخدم §6.7–6.8 (سطران 66–67) وجدول §6 (سطر 58)، حدود
المسارات في [بحث 0](RESEARCH_PHASE0.md) §3، وسلسلة التوريد T12 في
[الملحق](RESEARCH_APPENDIX_LEGAL_THREAT.md).

## 1) حدّ المنتج

طبقة شبكية لأجهزة بلا Agent (تلفاز/ألعاب/إنترنت أشياء/ضيوف):
تحويل DNS بسياسات مجموعات، بلا أي وعد بمراقبة تطبيقات داخلية
تلك الأجهزة (§6.7). المنصات المرشحة للتصميم: OpenWrt وx86 Mini PC
وLinux Gateway وOPNsense — ترشيح منصات دراسة لا التزام منتج.

## 2) الأسطح والوظائف

- **كونسول موحد (ويب محلي):** خريطة شبكة بأجهزة موسومة من الولي
  فقط (أسماء وصفية يضعها هو؛ المعرّفات الملاحظة داخلية)، مجموعات
  VLAN/سياسات لكل مجموعة بفئات DNS الست عشرة، جداول لكل مجموعة،
  صحة خدمات البوابة مفككة الحالات (كـHub)، ونسخ/استعادة إعدادات
  موقعة بتراجع.
- **هوية الأجهزة:** تعيين DHCP بحدّين معلنين: عناوين MAC العشوائية
  الحديثة تجعل الهوية غير مستقرة — الواجهة تطلب تأكيد الولي عند
  تغيّر البصمة ولا تدمج صامتًا؛ جهاز مجهول يهبط بمجموعة مقيدة
  (ضيوف) افتراضيًا لا بمجموعة الأسرة.
- **رؤية التجاوز الصادقة:** جهاز يمرّر DNSه المشفر الخاص يظهر
  بفئة «يتجاوز بوابة الشبكة» بحالة جزئية على مستوى الشبكة —
  البوابة ترى فئات التدفق محليًا فقط، لا محتوى، ولا تدّعي منع
  DoH (ممنوعات `ARCHITECTURE.md:93` تمتد هنا).

## 3) أمن البوابة (نقطة عنق زجاجة الشبكة كله)

اختراق البوابة اختراق DNS المنزل كله لذا: إدارة محلية للشبكة
الموثوقة افتراضيًا (إدارة عن بُعد قرار لاحق منفصل لا افتراض)،
تحديثات موقعة بتراجع (T12)، إعدادات موقعة قابلة للاستعادة، وسجل
تدقيق محلي بلا تصدير خام افتراضيًا. مخزون أجهزة الأسرة الملاحظ
بيانات تشغيلية بحساسية موضعها بسياسة P0-4 عند اعتمادها.

## 4) معايير قبول (محاكاة شبكة قبل أي منتج)

- [ ] مجموعتان (أطفال/ضيوف) بسياستي DNS مختلفتين بالمحاكاة،
      وجهاز تلفاز واحد يخضع لفئته بلا Agent إطلاقًا.
- [ ] جهاز مجهول يهبط بالمقيدة، وجهاز متجاوز DoH يظهر «حماية
      جزئية شبكية» بنصها لا أخضر مجرد.
- [ ] تغيّر بصمة MAC عشوائية يفتح طلب تأكيد ولي ولا يدمج الجهازين.
- [ ] إدارة عن بُعد معطّلة افتراضيًا بالمحاكاة، وتراجع إعدادات
      بعد كسر محاكى يعيد السليم بسجل ظاهر.
- [ ] لا وعد مراقبة تطبيقات داخلية بأي نص بالمحاكاة كلها.

---

## 5) Embedded DNS Core (Phase 6) — Embassy + embassy-net

**القرار:** **تبنّى** (Research Cycle 3) — نواة DNS مدمجة للجهاز المنزلي المخصص (Router/Gateway hardware device). مكمل لـ `hickory-dns` (الذي يخدم Android/server)، ليس بديلاً.

### Hardware Targets
| الهدف | الميزات | حالات الاستخدام |
|--------|---------|----------------|
| **ESP32-C3** | RISC-V single-core، WiFi 2.4GHz، Bluetooth 5، 400KB SRAM | بوابة منزلية منخفضة التكلفة، DNS forwarder |
| **RP2040-W** | Dual-core Cortex-M0+، WiFi 2.4GHz، 264KB SRAM | جهاز مدمج فائق الصغر، edge DNS cache |
| **STM32H7** | Cortex-M7 @ 480MHz، Ethernet + WiFi (via module)، 1MB+ RAM | Gateway أداء عالي، Enterprise/Institutional |

### embassy-net DNS Client Configuration
```rust
// embedded-dns/Cargo.toml
[dependencies]
embassy-net = { version = "0.6", features = ["dns", "tcp", "udp", "dhcpv4"] }
embassy-time = "0.4"
embedded-nal-async = "0.1"
esp-hal = { version = "0.23", features = ["esp32c3", "wifi", "ble"] } // للـ ESP32
// أو rp2040-hal، stm32h7xx-hal للأهداف الأخرى
```

```rust
// embedded-dns/src/dns_client.rs
use embassy_net::dns::DnsSocket;
use embassy_net::Stack;
use embassy_time::{Duration, Timer};
use embedded_nal_async::Dns;

pub struct EmbeddedDnsClient {
    stack: Stack<'static>,
    dns_servers: heapless::Vec<Ipv4Addr, 3>,
}

impl EmbeddedDnsClient {
    pub fn new(stack: Stack<'static>) -> Self {
        Self {
            stack,
            dns_servers: heapless::Vec::new(),
        }
    }

    pub async fn resolve(&self, hostname: &str) -> Result<Ipv4Addr, DnsError> {
        let dns = DnsSocket::new(self.stack);
        let addrs = dns.query(hostname, DnsQueryType::A).await?;
        addrs.into_iter().next().ok_or(DnsError::NoAnswer)
    }

    // تستعلم من hickory-dns المركزي (Family Hub) كـ upstream
    pub async fn resolve_via_hub(&self, hostname: &str, hub_ip: Ipv4Addr) -> Result<Ipv4Addr, DnsError> {
        let dns = DnsSocket::new(self.stack);
        // استخدم hub_ip كخادم DNS مخصص
        let addrs = dns.query_with_server(hostname, DnsQueryType::A, hub_ip).await?;
        addrs.into_iter().next().ok_or(DnsError::NoAnswer)
    }
}
```

### تكامل مع hickory-dns Upstream (Family Hub)
- الجهاز المدمج يعمل كـ **DNS forwarder/cache** محلي
- الاستعلامات المحلية (LAN devices) → cache المدمج → إذا miss: forward لـ **Family Hub** (hickory-dns على Rust core)
- Family Hub يطبق السياسات، الفلاتر، DNSSEC، ثم يرد
- الجهاز المدمج يخزن النتيجة في cache محلي (TTL محترم)
- **ميزة:** لا حاجة لتكرار منطق الفلاتر/السياسات على الجهاز المدمج — المركزي يتولى ذلك

### Power/Performance Profile للـ Embedded Context
| المقياس | الهدف | ملاحظات |
|----------|-------|---------|
| **DNS Query Latency (cache hit)** | **< 10ms** | محلي بالكامل، لا شبكة |
| **DNS Query Latency (cache miss → Hub)** | **< 50ms** | يعتمد على LAN latency + Hub processing |
| **Memory Footprint** | **< 256KB RAM** | embassy-net + DNS cache + buffers |
| **Flash Usage** | **< 512KB** | binary + certificates |
| **Power (idle)** | **< 50mW** | ESP32-C3 deep sleep بين الاستعلامات |
| **Power (active query)** | **< 200mW** | WiFi TX/RX |
| **Concurrent Queries** | **16** | محدود بـ embassy-net buffer pools |
| **Cache Entries** | **512** | LRU eviction، TTL-aware |

### مخاطر موثقة
- **embassy-net DNS feature issues:** GitHub issue #3026 يذكر مشاكل محتملة في DNS resolution — يتطلب testing على hardware حقيقي
- **Hardware dependency:** يتطلب أجهزة مستهدفة للاختبار (ESP32-C3 dev board كبداية)
- **No DNSSEC on embedded:** التحقق من DNSSEC يتم على Hub (hickory-dns)، الجهاز المدمج يثق في Hub عبر قناة آمنة (mTLS أو pre-shared key)
- **Limited to embedded targets:** ليس بديلاً لـ hickory-dns على Android/server — تكامل مكمل فقط

### معايير قبول لـ Phase 6 (عند التنفيذ)
- [ ] ESP32-C3 resolves `example.com` عبر embassy-net + forwards to Hub
- [ ] Cache hit latency < 10ms على device
- [ ] Cache miss → Hub latency < 50ms على LAN محلي
- [ ] Memory usage < 256KB تحت حمل 16 استعلام متزامن
- [ ] Device يعمل 24h+ بدون restart (watchdog + embassy executor)
- [ ] Firmware update موقعة (T12 supply chain) مع rollback
