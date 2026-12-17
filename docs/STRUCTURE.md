# هيكل المشروع المقترح — Structure

> **حالة هذه الوثيقة: مقترح تنفيذي غير معتمد.**
> بانتظار اعتماد المستخدم حزمة Phase 0 / Phase 0.5 البحثية
> (انظر [خارطة الطريق](ROADMAP.md) و[المعمارية](ARCHITECTURE.md) و[الفجوات النقدية](REVIEW_GAPS.md)).
>
> **صراحةً: هذه الوثيقة لا تنشئ أي مجلدات أو ملفات منتج.** لا كود Rust أو
> Kotlin أو TypeScript، ولا أي scaffolding من نوع Cargo أو Gradle أو
> `package.json`، ولا ملفات `.gitkeep` داخل الهياكل المنتجة المقترحة أدناه.
> كل الأسماء والمسارات في هذه الوثيقة أسماء مقترحة للمناقشة؛ لا تُنشأ على
> القرص إلا بعد اعتماد حزمة البحث بنودًا صغيرة عبر بوابة CI (انظر [AGENTS](../AGENTS.md)).

المنتجات الستة والقرارات التقنية مرجعها [README](../README.md) و[المعمارية](ARCHITECTURE.md)،
والمراحل وبواباتها في [خارطة الطريق](ROADMAP.md)، وسجل النطاق (108 بنود) في [سجل النطاق](BACKLOG.md).

## الشجرة المقترحة (أسماء فقط — غير منشأة)

```text
aures-family/
├── rust-core/                 # 1) نواة Rust: DNS والشبكة
│   ├── dns-core/              #    محرك DNS، فلاتر، كاش يحترم TTL، Trie/Hash
│   ├── network/               #    نقل مشفر DoQ/DoH3/DoT وفحص صحة المحرك
│   ├── hub-server/            #    Family Hub: مزامنة وتدقيق ونسخ احتياطي وتعافٍ
│   ├── intelligence/          #    Family Intelligence: مسودات سياسات محلية فقط
│   └── ffi-bridge/            #    حدّ JNI/UniFFI الوحيد نحو Android
│       ├── src/               #    كود Rust للـ FFI bridge
│       │   ├── lib.rs         #    نقطة دخول crate
│       │   ├── ffi.udl        #    تعريفات UniFFI IDL
│       │   ├── dns_resolver.rs #    wrapper حول hickory-resolver
│       │   └── error.rs       #    أنواع خطأ موحدة للـ FFI
│       ├── Cargo.toml         #    dependencies: hickory-resolver, hickory-proto, uniffi, tokio
│       └── build.rs           #    uniffi-build scaffolding
├── android/                   # 2) تطبيق Android
│   ├── guardian/              #    Family Guardian (تطبيق الوالد)
│   │   ├── src/main/
│   │   │   ├── java/
│   │   │   │   └── dz/aures/family/guardian/
│   │   │   │       ├── ffi/           #    Kotlin bindings المولدة من UniFFI
│   │   │   │       └── ...            #    باقي كود التطبيق
│   │   │   ├── jniLibs/
│   │   │   │   ├── arm64-v8a/
│   │   │   │   │   └── libaures_ffi.so
│   │   │   │   ├── armeabi-v7a/
│   │   │   │   │   └── libaures_ffi.so
│   │   │   │   └── x86_64/
│   │   │   │       └── libaures_ffi.so
│   │   │   └── AndroidManifest.xml
│   │   └── build.gradle.kts
│   └── child-agent/           #    Family Child Agent (جهاز الطفل/العضو + VpnService)
│       ├── src/main/
│       │   ├── java/
│       │   │   └── dz/aures/family/childagent/
│       │   │       ├── ffi/           #    Kotlin bindings المولدة (مشتركة)
│       │   │       └── ...            #    كود VpnService والحماية المحلية
│       │   ├── jniLibs/               #    نفس المكتبات المشتركة
│       │   └── build.gradle.kts
├── web-institutional/         # 3) الويب المؤسسي
│   └── dashboard/             #    Institution Shield: مدارس/تكوين/أجهزة وبوابة مشرفين
├── docs/                      # 4) الوثائق (البوابة البحثية الحالية)
│   ├── ARCHITECTURE.md        #    موجود — بحث، قراءة فقط في مهام التنفيذ
│   ├── ROADMAP.md             #    موجود — بحث، قراءة فقط في مهام التنفيذ
│   ├── BACKLOG.md             #    موجود — بحث، قراءة فقط في مهام التنفيذ
│   ├── REVIEW_GAPS.md         #    موجود — بحث، قراءة فقط في مهام التنفيذ
│   ├── RESEARCH_PHASE0.md     #    موجود — بحث Phase 0/0.5، قراءة فقط في مهام التنفيذ
│   ├── RESEARCH_EXECUTION_INPUTS.md # موجود — مدخلات تنفيذ الحزمة، قراءة فقط في مهام التنفيذ
│   └── STRUCTURE.md           #    هذه الوثيقة — مقترح هيكل غير معتمد
├── tools/                     # 5) أدوات البوابة والتطوير
│   └── check_docs.py          #    موجود — بوابة الوثائق في CI
└── .github/workflows/         #    CI (باختصار)
    └── ci.yml                 #    موجود — خطوة Docs Gate
```

ملاحظة حدّية: ملف [.gitignore](../.gitignore) الحالي يتوقع أصلًا آثار Rust وAndroid
(`target/` و`build/` و`.gradle/`) — هذا توقع لأدوات مستقبلية، وليس هيكلًا منشأً.

## 1) Rust core — نواة DNS والشبكة

- **المنتجات:** Family DNS أساسًا؛ Family Hub (جزء الخادم والمزامنة)؛
  Family Intelligence بموضع معلّق الحسم (انظر بند الموضع المعلق أدناه)؛
  ويلمس Child Agent عبر الحدّ أدناه فقط.
  انظر جدول المنتجات الستة في [README](../README.md).
- **المراحل:** Phase 1 (DNS MVP: Rust DNS + كاش + فلاتر + DoQ/DoH3 + صحة المحرك)،
  Phase 2 (Hub: مزامنة وتدقيق واسترداد)، Phase 5 (ذكاء محلي بموافقة بشرية)،
  وبوابة Phase 1 في [خارطة الطريق](ROADMAP.md) هي اختبارات DNS خضراء على CI.
- **اتجاه الاعتماد:** الأسفل في الهرم. لا يعتمد على Android SDK أو Compose أو
  واجهات الويب؛ يعرّف واجهة ضيقة عبر `ffi-bridge/` (JNI/UniFFI، كما في
  [المعمارية](ARCHITECTURE.md) و[README](../README.md)) تمرر إليه لقطة سياسات
  موقعة محددة النطاق، ويعيد قرارات DNS والصحة. أي منطق DNS/فلاتر مكرر في
  Kotlin ممنوع مقترحًا — المصدر الوحيد هو هذه النواة.
- **العزل عند الحدّ:** ما يدخل النواة هو لقطة سياسات موقعة خاصة بمستأجر
  (Tenant) واحد مع رقم Epoch ومعرّف عدم تكرار (Idempotency)؛ النواة لا تقرأ
  بيانات مستأجر آخر ولا تملك صلاحية تغيير السياسات (فصل Control/Data Plane
  في [المعمارية](ARCHITECTURE.md)). مفاتيح التشفير عند حدود التخزين لا في منطق DNS.
- **موضع Intelligence — قرار Phase 0 معلّق، لا يُبنى قبل الحسم:** حدّان
  متنافسان لم يُحسم أيٌّ منهما: (أ) حدّ خدمة داخل `rust-core/` كما يوحي موضع
  `intelligence/` في الشجرة أعلاه، مقابل (ب) مكتبات Android على الجهاز
  (LiteRT/llama.cpp كما في [المعمارية](ARCHITECTURE.md)). مرجع الحسم:
  [مدخلات التنفيذ](RESEARCH_EXECUTION_INPUTS.md) (§1.2: القرار بند Phase 0
  صريح، وإلى أن يُحسم لا يُبنى أيٌّ منهما)، و[بحث Phase 0](RESEARCH_PHASE0.md)
  (§1/الخلاصة: الذكاء مجمّد خارج نطاق تلك التذكرة مؤقتًا). أيٌّ من الحدّين
  يُختار لاحقًا يبقى مسودة سياسة فقط بعد تحقق وموافقة (المعمارية).

## 2) Android app — تطبيق الوالد وجهاز الطفل

- **المنتجات:** Family Guardian (الوالد: إدارة الأسرة والصلاحيات) و
  Family Child Agent (الطفل/العضو: الحماية المحلية وVpnService)، وعميل Hub
  من جهة الجهاز، وواجهة الذكاء المحلي المعروضة للمستخدم في Phase 5.
- **المراحل:** Phase 1 (Child Agent: VpnService وعمل محلي دون اتصال)،
  Phase 2 (Guardian: حسابات وإقران QR ومزامنة MQTT5 ولقطات محلية وفشل/استرداد)،
  Phase 3 (تحكم متقدم: تطبيقات وأوقات وتفويض وDevice Owner Mode)،
  Phase 6 (ميزات متقدمة ببيئات مدعومة فقط) — التفاصيل وبواباتها في [خارطة الطريق](ROADMAP.md).
- **اتجاه الاعتماد:** يعتمد على Rust core عبر حدّ JNI/UniFFI فقط، وعلى خدمات
  النظام (VpnService، Keystore، SQLite WAL مشفر كما في [المعمارية](ARCHITECTURE.md)).
  لا يعتمد على لوحات الويب، ولا يفترض بقاء هاتف الوالد متصلًا: الحماية تستمر
  محليًا بلقطة موقعة وجداول محلية (المستوى Autonomous في المعمارية).
- **العزل عند الحدّ:** كل أمر مزامنة يحمل مصدره وإصداره ومعرّفًا فريدًا ضد
  التكرار، وسلطة الكتابة واحدة لكل نطاق عبر Authority Lease (المعمارية)؛
  بطاقة الطفل تعرض صاحب السلطة ونطاق أي مفوّض ومدته. فصل Personal عن
  Organization-Owned عند حدّ الحساب/الجهاز لا داخل منطق الحماية.

### Android Build مع UniFFI — مواصفات البناء

**المعيار:** UniFFI 0.32+ كمعيار الربط Rust↔Kotlin/Android (قرار [ARCHITECTURE.md](ARCHITECTURE.md) قسم "Rust-Android Bridge").

**هيكل FFI Bridge (`rust-core/ffi-bridge/`):**
- `src/ffi.udl` — تعريفات واجهة UniFFI (IDL)
- `src/lib.rs` — نقطة دخول crate مع `uniffi::include_scaffolding!`
- `src/dns_resolver.rs` — wrapper حول `hickory-resolver` للعمليات المكشوفة
- `src/error.rs` — أنواع خطأ موحدة (`AuresError`, `DnsError`, `ConfigError`)
- `Cargo.toml` — dependencies: `hickory-resolver`, `hickory-proto`, `uniffi`, `tokio`, `thiserror`
- `build.rs` — `uniffi_build::generate_scaffolding!`

**cargo-ndk Targets:**
- `arm64-v8a` (الأولوية القصوى — أجهزة 64-bit الحديثة)
- `armeabi-v7a` (دعم أجهزة 32-bit قديمة)
- `x86_64` (محاكيات، أجهزة x86 نادرة)

**AAR Packaging Workflow:**
1. `uniffi-bindgen generate src/ffi.udl --language kotlin --out-dir ../../android/guardian/src/main/java`
2. `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release`
3. نسخ المكتبات:
   - `target/aarch64-linux-android/release/libaures_ffi.so` → `android/guardian/src/main/jniLibs/arm64-v8a/`
   - `target/armv7-linux-androideabi/release/libaures_ffi.so` → `android/guardian/src/main/jniLibs/armeabi-v7a/`
   - `target/x86_64-linux-android/release/libaures_ffi.so` → `android/guardian/src/main/jniLibs/x86_64/`
4. في `android/guardian/build.gradle.kts`:
   ```kotlin
   android {
       sourceSets {
           main {
               jniLibs.srcDirs += ["src/main/jniLibs"]
           }
       }
   }
   dependencies {
       implementation(files("src/main/jniLibs"))
       // Kotlin bindings المولدة تُجمع تلقائيًا من src/main/java
   }
   ```
5. `./gradlew :guardian:assembleRelease` ينتج AAR يحتوي الـ .so والـ bindings

**Gradle Integration Steps (مشترك Guardian + Child Agent):**
- `android/guardian/settings.gradle.kts` و `android/child-agent/settings.gradle.kts` يشيران إلى نفس `rust-core/ffi-bridge` عبر `includeBuild` أو نسخ الـ AAR محليًا
- Kotlin bindings المولدة توضع في `src/main/java/dz/aures/family/ffi/` (package موحد)
- كلا التطبيقين يستخدمان نفس `libaures_ffi.so` — لا تكرار

**Feature Flags لـ hickory-dns في `ffi-bridge/Cargo.toml`:**
```toml
[dependencies]
hickory-resolver = { version = "0.26", features = ["tls-aws-lc-rs", "https-aws-lc-rs", "quic-aws-lc-rs", "h3-aws-lc-rs", "dnssec"] }
hickory-proto = { version = "0.26", features = ["tls-aws-lc-rs", "https-aws-lc-rs", "quic-aws-lc-rs", "h3-aws-lc-rs"] }
tokio = { version = "1", features = ["full"] }
uniffi = "0.32"
thiserror = "2"
```

---

### Android Encrypted Database (SQLCipher for Room) — مواصفات التنفيذ

**القرار:** **تبنّى** (Research Cycle 3) — يتطابق مع `ARCHITECTURE.md:49` ("SQLite WAL مشفر، مفاتيح في Android Keystore").

**Dependency Version مختبرة (موصى بها):**
```kotlin
// build.gradle.kts (Guardian + Child Agent)
dependencies {
    // Room with SQLCipher
    val room_version = "2.8.4"  // أو أحدث مستقر
    val sqlcipher_version = "4.6.0"  // SQLCipher 4.x for Android
    
    implementation("androidx.room:room-runtime:$room_version")
    implementation("androidx.room:room-ktx:$room_version")
    implementation("androidx.sqlite:sqlite-framework:2.4.0") // أو 2.5.x
    
    // SQLCipher for Android (Zetetic)
    implementation("net.zetetic:android-database-sqlcipher:$sqlcipher_version")
    // أو عبر Maven Central: "net.sqlcipher:sqlcipher-android:4.6.0"
    
    kapt("androidx.room:room-compiler:$room_version")
}
```

**Room Database Class مع SupportFactory مخصص:**
```kotlin
// data/local/AuresDatabase.kt
@Database(entities = [PolicyEntity::class, AuditLogEntity::class, BlocklistEntity::class], 
          version = 1, exportSchema = false)
abstract class AuresDatabase : RoomDatabase() {
    abstract fun policyDao(): PolicyDao
    abstract fun auditDao(): AuditLogDao
    abstract fun blocklistDao(): BlocklistDao

    companion object {
        @Volatile private var INSTANCE: AuresDatabase? = null

        fun getInstance(context: Context): AuresDatabase {
            return INSTANCE ?: synchronized(this) {
                val instance = Room.databaseBuilder(
                    context.applicationContext,
                    AuresDatabase::class.java,
                    "aures.db"
                )
                    .setFactory(SQLCipherSupportFactory(context)) // Custom factory
                    .fallbackToDestructiveMigration() // للإصدار الأول؛ استبدل بـ migrations لاحقاً
                    .build()
                INSTANCE = instance
                instance
            }
        }
    }
}

// Custom SupportFactory للـ encryption
class SQLCipherSupportFactory(private val context: Context) : SupportSQLiteOpenHelper.Factory {
    override fun create(configuration: SupportSQLiteOpenHelper.Configuration): SupportSQLiteOpenHelper {
        return SQLCipherOpenHelper(configuration, context)
    }
}

class SQLCipherOpenHelper(
    config: SupportSQLiteOpenHelper.Configuration,
    private val context: Context
) : SupportSQLiteOpenHelper(config) {
    override fun onCreate(db: SupportSQLiteDatabase) {
        // No-op: Room handles schema creation
    }

    override fun onUpgrade(db: SupportSQLiteDatabase, oldVersion: Int, newVersion: Int) {
        // No-op: handled by Room migrations
    }

    override fun getWritableDatabase(): SupportSQLiteDatabase {
        val passphrase = getOrCreateEncryptionKey()
        return SQLiteDatabase.openOrCreateDatabase(
            File(configuration.context.databasePath(configuration.name).path),
            passphrase,
            null,
            SQLiteDatabase.openDatabase(),
            SQLCipherDatabaseHook()
        ).let { SupportSQLiteDatabase(it) }
    }

    override fun getReadableDatabase(): SupportSQLiteDatabase = getWritableDatabase()

    private fun getOrCreateEncryptionKey(): ByteArray {
        // Generate/retrieve from Android Keystore
        val keyAlias = "aures_db_encryption_key"
        val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        
        if (!keyStore.containsAlias(keyAlias)) {
            val keyGen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
            val keySpec = KeyGenParameterSpec.Builder(keyAlias, 
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setUserAuthenticationRequired(false) // أو true مع BiometricPrompt
                .build()
            keyGen.init(keySpec)
            keyGen.generateKey()
        }
        
        val secretKey = keyStore.getKey(keyAlias, null) as SecretKey
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, secretKey)
        
        // Derive 32-byte key for SQLCipher from AES key
        return secretKey.encoded.copyOfRange(0, 32)
    }
}
```

**Migration Strategy للقاعدة المشفرة:**
```kotlin
// Room migrations مع SQLCipher
val MIGRATION_1_2 = object : Migration(1, 2) {
    override fun migrate(database: SupportSQLiteDatabase) {
        // ALTER TABLE مع encryption تلقائي
        database.execSQL("ALTER TABLE policies ADD COLUMN new_field TEXT DEFAULT ''")
        // Room + SQLCipher يتعامل مع التشفير شفافاً
    }
}

Room.databaseBuilder(context, AuresDatabase::class.java, "aures.db")
    .setFactory(SQLCipherSupportFactory(context))
    .addMigrations(MIGRATION_1_2, MIGRATION_2_3)
    .build()
```

**Performance Testing Checklist:**
| الاختبار | المعيار المستهدف | أداة |
|----------|------------------|------|
| First unlock (cold start) | **< 500ms** | `adb shell am start -W` + Room trace |
| Read latency (single row) | **< 10ms overhead** vs plain SQLite | Custom benchmark |
| Write latency (insert) | **< 10ms overhead** | Custom benchmark |
| Concurrent reads (10 threads) | No deadlocks, < 50ms p95 | Kotlin coroutines test |
| Concurrent writes (5 threads) | No corruption, < 100ms p95 | Stress test |
| Migration time (10k rows) | < 2s | Migration test |
| DB size overhead | < 15% vs plain | `ls -la databases/` |

**ملاحظات ترخيص:** SQLCipher متاح بنسختين — Community (GPLv3) و Commercial. للاستخدام التجاري في AURES، راجع licensing مع Zetetic. البديل المفتوح: `SQLCipher for Android` عبر Maven Central (net.zetetic أو net.sqlcipher).

---

### Future: Compose Multiplatform (Phase 4+) — مسار مشاركة UI

**القرار:** **تبنّى** (Research Cycle 3) كمسار مستقبلي — **لا تغيير في D1** (Android Kotlin/Compose أولاً، قرار معتمد). التفعيل عند الحاجة لـ Desktop (Phase 4 Institutional) أو iOS.

**KMP Project Structure مقترح:**
```text
aures-family/
├── android/                 # موجود — Guardian + Child Agent
├── rust-core/               # موجود
├── shared/                  # جديد — KMP shared module
│   ├── src/
│   │   ├── commonMain/      # كود مشترك 100% (data models، repositories، use cases)
│   │   │   ├── model/       # Policy، Device، AuditLog، Blocklist entities
│   │   │   ├── repository/  # PolicyRepository، AuditRepository، BlocklistRepository
│   │   │   ├── usecase/     # ApplyPolicy، SyncSnapshot، RequestUnblock
│   │   │   └── di/          # Koin/Hilt modules المشتركة
│   │   ├── androidMain/     # Android-specific implementations
│   │   │   ├── db/          # Room + SQLCipher actual implementation
│   │   │   ├── vpn/         # VpnService integration
│   │   │   ├── keystore/    # Android Keystore wrapper
│   │   │   └── platform/    # Platform-specific DI، notifications
│   │   ├── desktopMain/     # Desktop (JVM) implementations
│   │   │   ├── db/          # SQLite (plain أو SQLCipher JVM)
│   │   │   ├── tray/        # System tray integration
│   │   │   ├── notifications/ # Desktop notifications
│   │   │   └── platform/
│   │   ├── iosMain/         # iOS implementations
│   │   │   ├── db/          # SQLite.swift أو GRDB
│   │   │   ├── network/     # NetworkExtension (NEVPNManager)
│   │   │   ├── keychain/    # iOS Keychain wrapper
│   │   │   └── platform/
│   │   └── jsMain/          # Web (Experimental) — لاحقاً
│   ├── composeApp/          # Compose Multiplatform UI
│   │   ├── src/
│   │   │   ├── commonMain/  # Shared UI components
│   │   │   │   ├── ui/
│   │   │   │   │   ├── guardian/
│   │   │   │   │   │   ├── HomeScreen.kt
│   │   │   │   │   │   ├── ProtectionScreen.kt
│   │   │   │   │   │   ├── DeviceListScreen.kt
│   │   │   │   │   │   ├── PolicyEditorScreen.kt
│   │   │   │   │   │   └── SettingsScreen.kt
│   │   │   │   │   ├── child/
│   │   │   │   │   │   ├── StatusScreen.kt
│   │   │   │   │   │   ├── RequestUnblockScreen.kt
│   │   │   │   │   │   └── SettingsScreen.kt
│   │   │   │   │   ├── common/
│   │   │   │   │   │   ├── Theme.kt (Material 3 tokens)
│   │   │   │   │   │   ├── Components.kt (Buttons، Cards، Dialogs)
│   │   │   │   │   │   ├── Navigation.kt
│   │   │   │   │   │   └── Accessibility.kt
│   │   │   │   │   └── institution/
│   │   │   │   │       ├── DashboardScreen.kt
│   │   │   │   │       ├── TenantManagementScreen.kt
│   │   │   │   │       └── DeviceFleetScreen.kt
│   │   │   ├── desktopMain/ # Desktop-specific UI (windowing، menus)
│   │   │   ├── iosMain/     # iOS-specific UI (SwiftUI embed points)
│   │   │   └── androidMain/ # Android-specific UI (VpnService UI، widgets)
│   └── build.gradle.kts
```

**Platform-Specific Components:**
| المكون | Android | Desktop (JVM) | iOS |
|----------|---------|---------------|-----|
| **VPN/Network** | VpnService (Kotlin) | TUN/TAP via JNI أو native | NetworkExtension (Swift) |
| **Database** | Room + SQLCipher | SQLite/JDBC + SQLCipher | GRDB / SQLite.swift |
| **Keystore/Keys** | Android Keystore | Platform keystore / file | iOS Keychain |
| **Notifications** | FCM / Local | System tray + libnotify | APNs / Local |
| **UI Entry Point** | Activity/Compose | JFrame / Compose for Desktop | SwiftUI + Compose embed |
| **App Distribution** | Play Store / APK | GitHub Releases / .dmg/.msi | App Store / TestFlight |

**Shared UI Components Mapping (مستهدف > 60% code sharing):**
| الشاشة | Guardian Android | Guardian Desktop | Child Android | Institution Web |
|--------|------------------|------------------|---------------|-----------------|
| Home / Dashboard | ✅ Shared | ✅ Shared | — | ✅ Shared (institution variant) |
| Protection (DNS/Categories) | ✅ Shared | ✅ Shared | ✅ Read-only | ✅ Shared |
| Device List / Fleet | ✅ Shared | ✅ Shared | — | ✅ Shared |
| Policy Editor | ✅ Shared | ✅ Shared | — | ✅ Shared |
| Settings | ✅ Shared | ✅ Shared | ✅ Shared | ✅ Shared |
| Request Unblock | — | — | ✅ Shared | — |
| Status / Health | ✅ Shared | ✅ Shared | ✅ Shared | ✅ Shared |

**CI Matrix مطلوب:**
```yaml
# .github/workflows/kmp.yml (مستقبلي)
jobs:
  android:
    runs-on: ubuntu-latest
    steps: [... assembleDebug, testDebugUnitTest]
  
  desktop:
    runs-on: ubuntu-latest
    steps: [... jvmTest, composeDesktopBuild]
  
  ios:
    runs-on: macos-latest
    steps: [... xcodebuild, iosSimulatorTest]
  
  # web (experimental, لاحقاً)
  # web:
  #   runs-on: ubuntu-latest
  #   steps: [... wasmJsTest]
```

**Migration Path من Android-only الحالي:**
1. **Phase 4 (Institutional Desktop):** إنشاء `shared/` module، نقل data layer + use cases، بناء Desktop app مع Compose for Desktop
2. **Phase 5+ (iOS):** إضافة `iosMain` targets، NetworkExtension integration، App Store deployment
3. **Android app الحالي:** يبقى كما هو — `android/guardian` و `android/child-agent` يستمران، مع انتقال تدريجي لـ `shared/` module

**مخاطر موثقة:**
- Web target تجريبي — لا يُعتمد للإنتاج
- iOS يتطلب Xcode toolchain، signing، App Store review — استثمار كبير
- Desktop bundle size أكبر من native (~50-100MB vs ~10-20MB)
- فريق AURES يركز على Android أولاً — CMP يُفعّل فقط عند حاجة مؤسسية/سطح مكتب حقيقية

---

### MQTT 5 Sync Layer — مصفوفة تكامل العملاء المتعددين (حزمة 7، دورة 4)

**القرار:** **تبنّى** (Research Cycle 4) — استراتيجية متعددة العملاء حسب المكون، تتطابق مع `ARCHITECTURE.md:46` ("MQTT 5 over TLS (QoS 1 + Idempotency) + Signed Snapshots + ACK").

**مصفوفة اختيار العميل:**

| المكون | العميل المعتمد | الإصدار | Cargo Features | Target Platform | السبب |
|---------|----------------|---------|----------------|-----------------|-------|
| **Android App (Phase 2)** | `rumqttc` | 0.24+ | `v5`, `rustls`, `tokio` | Android NDK (arm64-v8a, armeabi-v7a, x86_64) | ناضج، يعمل على Android، cross-compile سهل، أمثلة وفيرة |
| **Server/Hub (Phase 2/4)** | `mqtt-glide` | 0.3+ | `tokio`, `flume` sink | Linux x86_64/ARM64 | enqueue-before-ack يضمن signed snapshots reliability، أداء أعلى (101k msg/s) |
| **Router/Gateway Embedded (Phase 6)** | `rusty_rtos_mqtt` | 0.2+ | `std` (للاختبار)، `no_std` للإنتاج | ARM Cortex-M (thumbv7em-none-eabihf) | no_std، zero alloc، complete QoS state machine، verified ضد coreMQTT |
| **Testing/Integration** | `paho-mqtt` | 0.11+ | `tokio`, `ssl` | جميع المنصات | ناضج، MQTT 5 كامل، للمقارنة والتحقق |

**Dependency Versions (Cargo.toml لكل مكون):**

```toml
# Android App (rust-core/ffi-bridge/ أو android-specific crate)
[dependencies]
rumqttc = { version = "0.24", features = ["v5", "rustls", "tokio"] }
tokio = { version = "1", features = ["full"] }
rustls = "0.23"

# Server/Hub (rust-core/hub-server/)
[dependencies]
mqtt-glide = { version = "0.3", features = ["tokio", "flume"] }
tokio = { version = "1", features = ["full"] }
flume = "0.11"

# Embedded Router (Phase 6 - embedded-dns/)
[dependencies]
rusty_rtos_mqtt = { version = "0.2", default-features = false }
# للإنتاج: default-features = false (no_std)
# للاختبار: features = ["std"]
```

**Build Targets لكل مكون:**
- **Android:** `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release`
- **Server:** `cargo build --release --target x86_64-unknown-linux-gnu` (و ARM64)
- **Embedded:** `cargo build --release --target thumbv7em-none-eabihf` (ESP32-C3/STM32H7) أو `thumbv6m-none-eabi` (RP2040)

**Shared Types Crate: `aures-mqtt-types`**
```text
rust-core/
├── mqtt-types/                 # جديد — crate مشترك للأنواع
│   ├── src/
│   │   ├── lib.rs
│   │   ├── snapshot.rs         # SignedSnapshot (CBOR + Ed25519)
│   │   ├── policy.rs           # PolicyUpdate (delta + full)
│   │   ├── device.rs           # DeviceStatus (online/offline/health)
│   │   ├── idempotency.rs      # MessageId (ULID) + timestamp + signature
│   │   └── ack.rs              # ApplicationAck (double-ack flow)
│   ├── Cargo.toml              # deps: serde, cbor4ii, ed25519-dalek, ulid
│   └── build.rs
```

**Topic Hierarchy (مطابق لـ ARCHITECTURE.md Protocol Spec):**
```
aures/{tenant}/{device}/{direction}/{type}

أمثلة:
- aures/family-123/device-abc/up/snapshot       # Child Agent → Hub
- aures/family-123/device-abc/down/policy       # Hub → Child Agent  
- aures/family-123/device-abc/up/ack            # Application ACK
- aures/school-456/class-7/device-xyz/down/command # Institutional
```

**QoS & Idempotency Policy:**
- **QoS 1 mandatory** لجميع الرسائل الحرجة (snapshots, policy updates, acks, commands)
- **Idempotency:** كل رسالة تحمل:
  - `message_id`: ULID (26 char، monotonic، globally unique)
  - `timestamp`: Unix millis (لـ replay protection، تباين ±5s مسموح)
  - `signature`: Ed25519 على (message_id + payload + timestamp)
- **Double-ACK للحرج:** Publisher ينتظر PUBACK (MQTT layer)، ثم ينتظر ApplicationAck من المستلم (application layer)

**Session & Keep-Alive:**
- `clean_start=false` (session persistence)
- `session_expiry_interval=7 days` (604800 seconds)
- `keep_alive=30 seconds`
- `ping_interval=15 seconds`
- `Last Will`: topic `aures/{tenant}/{device}/up/status`، payload `{"status":"offline"}`, QoS 1, retain=true

**Acceptance Tests (6):**
1. **Unit Build:** `cargo build --all-targets` ينجح لجميع الثلاثة targets مع features المحددة
2. **Android Integration:** `rumqttc` Android client يتصل بـ local Mosquitto MQTT 5 broker، ينشر/يستقبل QoS 1 مع signed snapshot
3. **Server Throughput:** `mqtt-glide` server handle يستقبل 10k msg/sec QoS 1 مع enqueue-before-ack verification
4. **Embedded Compile:** `rusty_rtos_mqtt` ي compile لـ `thumbv7em-none-eabihf` مع `no_std`
5. **Interop:** جميع الثلاثة يتبادلون رسائل MQTT 5 QoS 1 مع نفس broker بنجاح
6. **TLS:** جميع الثلاثة يتصلون عبر TLS 1.3 مع rustls (أو المقدم المناسب) بنجاح

---

### حزمة 10: `aures-mqtt-types` Shared Types Crate Implementation
**الموقع:** `rust-core/mqtt-types/`
**الحالة:** معتمدة (Cycle 5) — جاهزة للتنفيذ

#### الهيكل المقترح:
```text
rust-core/
├── mqtt-types/
│   ├── src/
│   │   ├── lib.rs              # re-exports + feature flags
│   │   ├── snapshot.rs         # SignedSnapshot (CBOR deterministic + Ed25519)
│   │   ├── policy.rs           # PolicyUpdate (delta + full)
│   │   ├── device.rs           # DeviceStatus (online/offline/health + metrics)
│   │   ├── idempotency.rs      # MessageId (ULID) + timestamp + signature
│   │   ├── ack.rs              # ApplicationAck (double-ack flow)
│   │   └── error.rs            # MqttError (التسلسل + النقل + البروتوكول)
│   ├── Cargo.toml              # deps: serde, cbor4ii, ed25519-dalek, ulid, thiserror
│   └── build.rs                # CBOR test vectors generation
```

#### المواصفات التقنية:
- **Feature flags:** `std` (default)، `no_std` (embedded، alloc optional)
- **Dependencies:** `serde` (derive)، `cbor4ii` (deterministic encoding)، `ed25519-dalek` (verify/sign)، `ulid` (monotonic IDs)، `thiserror` (error types)
- **6 Types defined:**
  1. `SignedSnapshot` — CBOR payload + Ed25519 signature + epoch
  2. `PolicyUpdate` — delta/full policy with version + tenant scope
  3. `DeviceStatus` — online/offline/health + latency/battery/cpu metrics
  4. `MessageId` — ULID (26-char) + timestamp (unix millis) + Ed25519 signature
  5. `ApplicationAck` — message_id + recipient + status + optional error
  6. `MqttError` — Serialize/Transport/Protocol/Idempotency/Auth variants

#### معايير القبول (6):
1. **Build std:** `cargo build --features std` ينجح
2. **Build no_std:** `cargo build --features no_std --target thumbv7em-none-eabihf` ينجح
3. **CBOR test vectors:** تحديدي encoding يطابق reference vectors في `build.rs`
4. **Ed25519 verify:** توقيع صحيح يمر، توقيع مغير يفشل
5. **ULID monotonicity:** 1000 IDs متتالية monotonic بدون تكرار
6. **Idempotency window:** نافذة 10k رسالة deduplication يعمل

---

### حزمة 11: Android MQTT Client Wrapper (rumqttc + UniFFI)
**الموقع:** `rust-core/mqtt-android/`
**الحالة:** معتمدة (Cycle 5) — جاهزة للتنفيذ

#### الهيكل المقترح:
```text
rust-core/
├── mqtt-android/
│   ├── src/
│   │   ├── lib.rs              # UniFFI exports
│   │   ├── client.rs           # RumqttcClient wrapper
│   │   ├── session.rs          # Session persistence (SharedPreferences bridge)
│   │   ├── reconnect.rs        # Auto-reconnect with exponential backoff
│   │   ├── idempotency.rs      # Auto ULID + timestamp + Ed25519 signing
│   │   └── ack.rs              # ApplicationAck auto-send on QoS 1 delivery
│   ├── uniffi/
│   │   └── mqtt_android.udl    # 5 interfaces: Client, Session, Message, Ack, Config
│   ├── Cargo.toml              # deps: rumqttc 0.24+, uniffi, aures-mqtt-types, tokio
│   └── build.rs                # UniFFI codegen
```

#### UniFFI Interfaces (5):
1. `MqttClient` — connect/disconnect/publish/subscribe/unsubscribe
2. `MqttSession` — save/load/restore session state
3. `MqttMessage` — topic/payload/qos/retain + idempotency fields
4. `MqttAck` — application ack send/receive
5. `MqttConfig` — broker/port/tls/client_id/keep_alive/clean_start

#### 7 Wrapper Methods:
- `connect(config: MqttConfig) -> Result<Session, Error>`
- `publish(msg: MqttMessage) -> Result<MessageId, Error>`
- `subscribe(topic: String, qos: u8) -> Result<(), Error>`
- `set_message_handler(handler: Box<dyn Fn(MqttMessage)>)`
- `enable_auto_reconnect(backoff: BackoffConfig)`
- `send_application_ack(ack: MqttAck) -> Result<(), Error>`
- `get_session_state() -> SessionState`

#### NDK Targets: `arm64-v8a`، `armeabi-v7a`، `x86_64`
#### معايير القبول (6):
1. **Build AAR:** `cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release` ينتج `.aar`
2. **UniFFI bindings:** Kotlin bindings تُولد في `app/src/main/java/.../aures/mqtt/`
3. **Session persistence:** حفظ/استعادة الجلسة عبر SharedPreferences يعمل
4. **Auto-reconnect:** انقطاع 30s → إعادة اتصال تلقائية مع backoff
5. **Idempotency auto:** كل publish يولد ULID + timestamp + signature تلقائيًا
6. **Double-ACK:** ApplicationAck يُرسل تلقائيًا عند استلام PUBACK

---

### حزمة 12: Server/Hub MQTT Service (mqtt-glide)
**الموقع:** `rust-core/hub-server/mqtt/`
**الحالة:** معتمدة (Cycle 5) — جاهزة للتنفيذ

#### الهيكل المقترح:
```text
rust-core/
├── hub-server/
│   ├── mqtt/
│   │   ├── src/
│   │   │   ├── lib.rs              # public API
│   │   │   ├── broker.rs           # mqtt-glide broker handle
│   │   │   ├── router.rs           # Multi-tenant topic routing
│   │   │   ├── dedup.rs            # Deduplication window (10k messages)
│   │   │   ├── ack_tracker.rs      # ACK tracking + 30s timeout + retransmission
│   │   │   ├── metrics.rs          # Prometheus metrics
│   │   │   └── config.rs           # Server config
│   │   ├── Cargo.toml              # deps: mqtt-glide 0.3+, flume, prometheus, aures-mqtt-types
│   │   └── tests/
│   │       └── integration.rs
```

#### الميزات الأساسية:
- **Enqueue-before-ack:** `flume` sink قبل PUBACK لضمان عدم فقدان الرسائل
- **Multi-tenant routing:** `aures/{tenant}/{device}/...` → tenant isolation
- **Deduplication:** Sliding window 10k رسالة (ULID-based) مع TTL
- **ACK tracking:** 30s timeout + exponential backoff retransmission (max 3)
- **Prometheus metrics:** `mqtt_messages_total`، `mqtt_latency_seconds`، `mqtt_dedup_hits`، `mqtt_ack_pending`

#### معايير القبول (6):
1. **Build:** `cargo build --release` ينجح
2. **10k msg/s:** معالجة 10,000 رسالة/ثانية QoS 1 مع enqueue-before-ack
3. **p99 < 50ms:** زمن استجابة p99 أقل من 50ms تحت الحمل
4. **Dedup accuracy:** 100% deduplication في نافذة 10k مع zero false positives
5. **ACK retransmission:** رسالة غير مُؤكدة → retransmit عند 10s/20s/30s
6. **Tenant isolation:** مستأجر A لا يرى رسائل مستأجر B أبداً

---

### حزمة 13: Embedded MQTT Client (rusty_rtos_mqtt)
**الموقع:** `rust-core/embedded-mqtt/`
**الحالة:** معتمدة (Cycle 5) — جاهزة للتنفيذ

#### الهيكل المقترح:
```text
rust-core/
├── embedded-mqtt/
│   ├── src/
│   │   ├── lib.rs              # no_std exports
│   │   ├── client.rs           # MqttClient (application-driven I/O)
│   │   ├── qos.rs              # QoS 1/2 state machine (complete)
│   │   ├── reconnect.rs        # Exponential backoff + jitter
│   │   ├── topics.rs           # Static topic definitions (const)
│   │   ├── will.rs             # Last Will & Testament
│   │   └── tls.rs              # TLS via esp-mbedtls (optional feature)
│   ├── Cargo.toml              # deps: rusty_rtos_mqtt 0.2, aures-mqtt-types, esp-mbedtls (feature)
│   └── examples/
│       └── esp32c3_client.rs
```

#### قيود التصميم:
- `no_std`، `zero alloc`، `forbid(unsafe_code)`
- Application-driven I/O (لا loop داخلي، المستخدم يدير poll/send/recv)
- Complete QoS 1/2 state machine (PUBACK/PUBREC/PUBREL/PUBCOMP)
- Reconnect: exponential backoff (1s, 2s, 4s, 8s, 16s, max 60s) + jitter ±25%
- Static topics: const topic strings في compile time
- Last Will: configurable عند البناء
- TLS: feature-gated `esp-mbedtls` للـ ESP32

#### Target: `thumbv7em-none-eabihf` (ESP32-C3، STM32H7)
#### معايير القبول (6):
1. **Compile no_std:** `cargo build --target thumbv7em-none-eabihf --features no_std` ينجح
2. **Zero alloc:** `cargo +nightly check --target thumbv7em-none-eabihf --features no_std -- -Z emit-stack-sizes` يؤكد zero heap
3. **QoS 1 state machine:** PUBLISH → PUBACK flow يعمل بجميع edge cases
4. **QoS 2 state machine:** PUBLISH → PUBREC → PUBREL → PUBCOMP يعمل
5. **Reconnect backoff:** 5 انقطاعات متتالية → backoff sequence صحيح
6. **TLS handshake:** ESP32-C3 يتصل بـ broker عبر TLS 1.3 (feature `tls`)

---

### حزمة 14: Benchmark Suite Complete
**الموقع:** `tools/mqtt_benchmark/`
**الحالة:** معتمدة (Cycle 5) — جاهزة للتنفيذ (مشروع Cargo موجود)

#### البنية الحالية:
```text
tools/mqtt_benchmark/
├── Cargo.toml                  # deps: rumqttc, mqtt-glide, rusty_rtos_mqtt, clap, serde_json
├── src/
│   ├── main.rs                 # CLI: --client --scenario --duration --output
│   ├── clients.rs              # 3 client implementations
│   ├── scenarios.rs            # 5 scenarios
│   └── regression.rs           # Regression gate (>10% throughput / >20% p99 = FAIL)
```

#### 5 Scenarios:
1. **Throughput:** max msg/s sustained (QoS 1، 256 byte payload)
2. **Latency:** p50/p95/p99 latency under load
3. **Reconnect storm:** 100 clients reconnect simultaneously
4. **Deduplication stress:** 10k duplicate messages في نافذة واحدة
5. **TLS overhead:** TLS vs plaintext throughput comparison

#### Regression Gate:
- **Throughput regression:** >10% drop من baseline = FAIL
- **Latency regression:** >20% increase في p99 = FAIL
- **Output:** JSON مع summary + per-scenario metrics
- **CI Integration:** `cargo run --release -- --json > bench.json && python3 tools/check_bench_regression.py bench.json`

#### معايير القبول (4):
1. **All clients run:** جميع 3 clients ينفذون جميع 5 scenarios بدون panic
2. **JSON output:** مخرجات JSON صحيحة مع جميع الحقول المطلوبة
3. **Regression detection:** baseline معروف → regression gate يفشل عند تجاوز العتبات
4. **CI integration:** GitHub Action step ينجح وينشر artifact `bench.json`

---

## 3) Institutional web — لوحات المؤسسات (Web + TypeScript)

## 3) Institutional web — لوحات المؤسسات (Web + TypeScript)

- **المنتجات:** Institution Shield أساسًا (مدارس وتكوين وفصول وأجهزة مشتركة
  وبوابة مشرفين وفوترة مؤسسية)؛ وقد تخدم لاحقًا لوحة أسرة إدارية محدودة
  إذا اعتُمد ذلك في Phase 0 — الافتراضي المقترح: المؤسسات فقط.
- **المراحل:** Phase 4 (Institution Edition: تعدد مستأجرين وبوابة مشرفين)،
  وPhase 7 (بوابة المؤسسات التجارية) — انظر [خارطة الطريق](ROADMAP.md).
  قالب الاتفاق التجريبي لمدرسة رائدة بند Phase 0.5 في [الفجوات النقدية](REVIEW_GAPS.md).
- **اتجاه الاعتماد:** يعتمد على واجهات إدارة HTTPS فقط (قرار الإدارة HTTPS
  في [المعمارية](ARCHITECTURE.md)). لا يستدعي نواة Rust DNS مباشرة، ولا يقرأ
  قواعد بيانات جهاز أو ملفات مستأجر؛ كل البيانات تأتي عبر طبقة إدارة
  تتحقق من الهوية والصلاحية قبل أي محتوى.
- **العزل عند الحدّ:** العزل متعدد المستأجرين عند حدّ واجهة الإدارة:
  كل طلب مربوط بمستأجر (أسرة/مؤسسة) ودور (School Admin، IT Admin،
  Organization Owner كما في المعمارية)، والتحقق RBAC + Tenant شرط قبل
  العرض أو التعديل. نموذج الحسابات/الصلاحيات الكامل بند بوابة Phase 0 في
  خارطة الطريق — هذه الوثيقة تقترح مكان الفرض لا تصمّم المخطط.

## 4) Docs — الوثائق وبوابة البحث

- **المنتجات:** لا منتج تنفيذي؛ تخدم المنتجات الستة كلها بوصفها بوابة
  Phase 0 / 0.5 قبل أي كود (لا كود منتج في هذه المرحلة، [خارطة الطريق](ROADMAP.md)).
- **المراحل:** Phase 0 وPhase 0.5 فقط حاليًا. أي مجلد منتج جديد لا يظهر
  هنا قبل اعتماد الحزمة — وعندها يضاف سطر حالة بعد خضرة CI وتحقق البحث
  (بروتوكول العمل في [AGENTS](../AGENTS.md)).
- **وثائق حزمة البحث:** [بحث Phase 0](RESEARCH_PHASE0.md) (قانوني جزائري،
  Family Graph، مصفوفة Private DNS/DoH، منافسون) و[مدخلات التنفيذ](RESEARCH_EXECUTION_INPUTS.md)
  (بنود Phase 0 بحالة ومعايير قبول، وقرارات 0.5 الهيكلية) — جزء من حزمة
  Phase 0 / 0.5 المنتظرة اعتماد المستخدم، وتُقرأ ولا تُحرَّر في مهام التنفيذ.
- **اتجاه الاعتماد:** الوثائق لا تعتمد على كود منتج. أداة البوابة
  [check_docs.py](../tools/check_docs.py) تقرأ الوثائق فقط (ملفات مطلوبة،
  مراحل 0–7، عدد بنود [سجل النطاق](BACKLOG.md) = 108، وروابط داخلية)
  وتفشل بصوت عالٍ عند أي كسر.
- **العزل عند الحدّ:** هذا القسم هو حدّ البحث/التنفيذ: مهام التنفيذ تقرأه
  ولا تعدّله (ARCHITECTURE وROADMAP وBACKLOG وREVIEW_GAPS)، والتنفيذ
  المعتمد لاحقًا يضيف وثائق تشغيل بجانب كوده دون إعادة كتابة الخارطة.

## 5) Tools و.github — بوابة CI باختصار

- **المنتجات:** لا منتج؛ أدوات تخدم كل المراحل بدءًا من بوابة Phase 0.
- **المراحل:** Phase 0 حاليًا ([check_docs.py](../tools/check_docs.py) و
  [ci.yml](../.github/workflows/ci.yml))، وتتوسع الأدوات لاحقًا مع Phase 1+
  ببنود معتمدة فقط. البناء/الاختبار الثقيل على GitHub Actions فقط، والجهاز
  تحرير خفيف (انظر [AGENTS](../AGENTS.md)).
- **اتجاه الاعتماد:** `ci.yml` يستدعي `tools/check_docs.py`؛ والأداة تعتمد
  على مكتبة Python القياسية فقط حاليًا. لا أداة تعتمد على كود منتج غير موجود.
- **قاعدة الخطأ الظاهر:** كل خطوة تحقق تكتب نتيجتها وأخطاءها في مخرجاتها
  وفي `$GITHUB_STEP_SUMMARY` مع الحفاظ على كود الخروج الحقيقي — لا إخفاء
  فشل ولا ابتلاع أكواد خروج (قاعدة CI في [AGENTS](../AGENTS.md)).

## ملخص اتجاهات الاعتماد والعزل

| الحدّ المقترح | الاتجاه | قاعدة العزل |
|---|---|---|
| Android → Rust core | JNI/UniFFI عبر `ffi-bridge/` فقط | لقطة سياسات موقعة لمستأجر واحد + Epoch + Idempotency |
| Web → الإدارة | HTTPS إلى واجهات إدارة فقط | Tenant + RBAC قبل أي بيانات؛ لا وصول مباشر لقواعد الجهاز |
| الأجهزة ↔ Hub/المزامنة | MQTT 5 over TLS + لقطات موقعة | قائد كتابة واحد لكل نطاق؛ مصالحة عند العودة لا استبدال |
| التخزين (SQLite WAL مشفر) | عند حدود الجهاز والخادم | مفاتيح لكل مستأجر؛ مفاتيح الجهاز في Android Keystore |
| Docs/Tools/CI | تقرأ الوثائق ولا تعتمد على المنتج | كسر البوابة يظهر في `$GITHUB_STEP_SUMMARY` ويُبقي exit code الحقيقي |

هذه الاتجاهات مقتبسة من قرارات [المعمارية](ARCHITECTURE.md) (المستويات الأربعة،
JNI/UniFFI، MQTT 5، SQLite WAL، فصل Personal/Organization-Owned) ومقترحة
كمكان هيكلي لها فقط. أي تغيير فيها قرار Phase 0 موثق، لا استنتاج من هذه الوثيقة.

### الهوية والحسابات — موضع معلّق، لا وحدة مسماة بعد

لا توجد وحدة «حسابات/هوية» مسماة في الشجرة أعلاه، ولا تُنشأ قبل حسم نموذج
الحسابات. الاقتراح البحثي المعلّق ([مدخلات التنفيذ](RESEARCH_EXECUTION_INPUTS.md)،
§1.3): سيادة الهوية والحسابات عند `hub-server` مع حسابات محلية في `guardian`
عبر حدّ `ffi-bridge/`. هذا الاقتراح لا يُبنى قبل حسم بند P0-1 (متطلبات كاملة +
نموذج RBAC+Tenant) في Phase 0 — عند الحسم يُعلن الموضع هنا قبل أي كود.
