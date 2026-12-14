# Ozden Transfer

Buğra Özden’in basic.js ve OzdenUI Minimal ile geliştirdiği küçük masaüstü FTP istemcisi. Dosya işlemlerini Tauri 2 üzerinden Rust yürütür. Uygulama, sistemin açık veya koyu temasını ve Türkçe ya da İngilizce dilini açılışta seçer.

## Başlangıç

1. Sunucu adı, port, kullanıcı adı ve parolayı gir. Adres alanına yalnızca sunucu adını yaz. Örneğin `ftp.example.com`.
2. Varsayılan FTPS seçeneği port 21 üzerinde açık TLS kullanır. Sunucunun sertifikası doğrulanamazsa bağlantı durur. Düz FTP seçildiğinde parola ve dosyalar şifresiz gider. Uygulama bunun için onay ister.
3. Solda bilgisayardaki, sağda sunucudaki klasörü aç. Bir klasöre girmek için çift tıkla veya seçip Enter'a bas. Yukarı ok bir üst klasöre çıkar. Sol paneldeki klasör düğmesi sistemin klasör seçicisini açar.
4. Soldan seçtiğin öğeleri **Yükle**, sağdan seçtiklerini **İndir** ile karşı panelde açık olan klasöre kopyala. Seçimi karşı panele sürükleyerek de aktarabilirsin. Kaynaktaki dosyalar korunur.
5. Artılı klasör düğmesi yeni klasör açar. Seçili dosya veya klasörü sağ tıkla ya da üç nokta menüsünü aç. Silme kalıcıdır. Yalnızca dosyalar ve boş klasörler silinebilir.

Durumu, aktarılan boyutu ve hataları pencerenin altından izleyebilirsin. Dosya filtreleri yalnızca açık klasörde çalışır.

## Toplu aktarım

- Birden fazla dosya veya klasör seçmek için ⌘ veya Ctrl ile tıkla. Shift ile aralık seçebilir, ⌘+A veya Ctrl+A ile görünen satırların tümünü seçebilirsin. Seçtiğin klasörün içeriği, boş alt klasörler dahil kopyalanır. Aynı adlı klasörlerin içeriği birleştirilir.
- Bilgisayarın dosya yöneticisinden sunucu paneline bıraktığın öğeler için önce hedefi kontrol edip yüklemeyi onayla.
- **Aktarımlar** bölümünde dosyalar sırayla işlenir. Yeni alt klasörler okundukça toplam öğe sayısı artar. Hız ve kalan süre o anda aktarılan dosyaya aittir. Ok düğmesi listeyi daraltır.
- Aynı adlı dosya varsa varsayılan seçim **Atla** olur. **Farklı kaydet** ile yeni bir ad seçebilir, hedefin üzerine yazabilir veya yalnızca kaynak daha yeniyse kopyalayabilirsin. FTP ve FTPS için uygulama sunucudan dosyanın değişiklik zamanını ayrıca ister. Bu bilgi alınamazsa otomatik tarih karşılaştırmasıyla üzerine yazmaz. **Kalan çakışmalara da uygula** seçeneği yeni ad verme dışında geçerlidir.
- **Vazgeç** ile kuyruğu durdurabilirsin. Tamamlanmış kopyalar yerinde kalır. **Yeniden dene** başarısız, iptal edilmiş ve bekleyen öğeleri tekrar işler. Bağlantı koptuysa önce aynı sunucuya bağlan. Klasörler değiştiyse uygulama ilk klasör çiftine dönmek için onay ister.

### Kesilen indirme

Uygulama açıkken bağlantı kesilirse son yarım indirme için geçici kopya korunabilir. Kaldığı yerden devam etmek için indirilen bölüm 64 KiB'tan büyük olmalı, sunucu dosya boyutunu ve değişiklik zamanını bildirmelidir.

Uygulama sunucuyu, dosya yollarını, boyutu, tarihi ve geçici kopyanın SHA-256 özetini denetler. Önceden indirilen bölümün tamamını sunucudan tekrar okuyup geçici kopyayla karşılaştırır. Bu nedenle devam işlemi ağ üzerinden tam indirme kadar veri aktarabilir. Yalnız kalan bölümü diske ekler. İçerik uyuşmazsa işlem durur ve mevcut hedef korunur. **Yeniden dene** ile baştan indirebilirsin.

Kuyruğu temizlediğinde, başka bir indirme başlattığında, başka bir sunucuya bağlandığında veya uygulamayı kapattığında yarım kopya korunmaz. İptal ettiğin aktarımlar ve kesilen yüklemeler baştan başlar.

## Kayıtlı bağlantılar

- Bağlantı bilgilerini girip **Siteyi kaydet** düğmesine bas. Siteye bir ad ver. Daha sonra sol üstteki listeden seçip bağlanabilirsin. Başka bir site için **Hızlı bağlantı** seçeneğine dön.
- Parola saklamak isteğe bağlıdır. Bağlanmadan önce parolayı girip siteyi kaydederken sistem anahtarlığı seçeneğini işaretle. Kayıtlı parolayı kullanmak için alanı boş bırak. Kaldırmak için bağlantıyı kesip **Siteyi güncelle** penceresinde işareti kaldır. Silinen siteye ait anahtarlık kaydı da kaldırılır.
- Kayıtlı bir siteye yeniden bağlanınca iki panel son açık klasörlere döner. **Yer imleri** menüsünden klasör çiftine bir ad verebilir, tek seçimle iki klasöre birlikte dönebilirsin. Bağlantı hedefini değiştirerek güncellemek eski klasörleri, yer imlerini ve önceki parola kaydını kaldırır.
- Uygulama ayar dizinindeki `sites.json` dosyası adres, kullanıcı adı, anahtar dosyası yolu, yer imleri, son klasörler ve onaylanan sunucu parmak izlerini içerir. Paylaşırken bu bilgilerin özel olabileceğini göz önünde bulundur.

## SFTP

1. Protokol listesinden **SFTP** seç. Standart port 22'dir. Sunucu özel port kullanıyorsa portu değiştir.
2. Parolayla bağlan veya **Özel anahtar** düğmesiyle anahtar dosyanı seç. Dosya korumalıysa anahtar parolasını gir. Uygulama bu parolayı saklamaz.
3. İlk bağlantıda SHA-256 parmak izini sunucu yöneticisinden aldığın değerle karşılaştır. Eşleşirse **Güven ve bağlan** düğmesini kullan. Uygulama sonraki bağlantılarda aynı sunucu adı ve port için parmak izini denetler. Değişiklikte oturum açılmaz. Site silinse bile sunucunun güven kaydı korunur.

## Sınırlar

- 0.3.2 sürümü pasif FTP, explicit FTPS ve SFTP destekler. Implicit FTPS desteği yoktur. FTPS, TLS 1.2 kullanır: her veri bağlantısı girişteki TLS oturumunu sürdürür (vsftpd'nin varsayılan şartı). Yalnızca TLS 1.3 kabul eden bir sunucuya bağlanamaz. Sonraki adımlar [geliştirme planında](plan.md) yer alır.
- Aktarımlar geçici dosyaya yazılır. Sunucuda yükleme için dosya oluşturma ve yeniden adlandırma yetkisi gerekir. SFTP sunucusu standart yeniden adlandırmayla üzerine yazmayı reddederse desteklenen sunucularda OpenSSH'in atomik değiştirme işlemi denenir. Hedef değiştirilemiyorsa **Yeniden dene** ile **Farklı kaydet** seçeneğini kullan. Bağlantı koparsa sunucuda bir `ozden-….part` dosyası kalabilir.
- Üzerine yazılan dosya izinlerini korur (örneğin 600 veya 755). FTP ve FTPS'te sunucu listede izinleri gösteriyorsa yeni dosyaya `SITE CHMOD` ile verilir. Sunucu bunu reddederse dosya değişmez, **Farklı kaydet** ile yükleyebilirsin. İndirilen yeni dosya bilgisayarın normal iznini alır.
- Sembolik bağlantılar ve desteklenmeyen adlar listede atlanır. Bir bağlantıyla aynı adda dosya yüklenmez. Sunucu listesinin okunamayan satırları varsa yeni yüklemeler durabilir. Sunucunun MLSD desteği yoksa LIST denenir.
- Klasör aktarımında en fazla 128 üst klasör izlenir. Ağ yanıtı beklenirken iptal isteğinin uygulanması gecikebilir.

## Geliştirme

Rust, Perl, C derleyicisi, Tauri 2'nin işletim sistemi bağımlılıkları ve paketleme için Tauri CLI gerekir. Proje kökünde çalıştır.

```sh
cargo run --locked
```

macOS uygulama paketi için aşağıdaki komutu kullan.

```sh
cargo tauri build --bundles app -- --locked
```

Çıktı `target/release/bundle/macos/Ozden Transfer.app` altında oluşur. Yerel derleme Apple dağıtım imzası taşımaz.

- `ui/` altında arayüz, basic.js, Open Sans ve kullanılan OzdenUI bileşenleri bulunur. Arayüz için npm veya derleyici gerekmez. Tarayıcıda açılan HTML dosyası tek başına bilgisayara veya sunucuya erişemez.
- `src-tauri/src/main.rs` pencereyi, IPC komutlarını ve oturumu yönetir. `files.rs` yerel işlemleri ve suppaftp üzerinden aktarımları gerçekleştirir. `batch.rs` kuyruktaki öğeleri işler. `download.rs` yarım indirmeyi doğrular. `sftp.rs` SSH bağlantısını ve SFTP işlemlerini, `sites.rs` profil ve anahtarlık kayıtlarını yönetir.
- `checks/` içindeki denemeler geçici dizinler ve yalnızca bu bilgisayardan erişilen sunucular kullanır. Python 3 ve OpenSSL gerekir.

```sh
cargo test --locked
python3 -m pip install --target .checks/python pyftpdlib pyOpenSSL
PYTHONPATH=.checks/python python3 checks/server.py
PYTHONPATH=.checks/python python3 checks/server.py --window
python3 -m pip install --target .checks/ssh asyncssh bcrypt
PYTHONPATH=.checks/ssh python3 checks/sftp.py
```

İlk Python denemesi FTP ve FTPS için klasörleri, çakışmaları, iptali ve yarım bir indirmeyi tamamlama işlemini denetler. İkincisi gerçek Tauri penceresinde çoklu seçim, kuyruk, yeniden deneme ve iki yönlü FTP aktarımını sınar. Pencere test sonunda kapanır. Test sertifikasına yalnızca geçici Rust test bağlantısı güvenir. Sistem sertifika deposu değişmez.

SFTP denemesi geçici bir sunucuda parola ve parola korumalı anahtar dosyasıyla aktarım yapar. Var olan hedefi değiştirmeyi ve sunucu değişikliği reddettiğinde ilk içeriğin korunmasını denetler. İsteğe bağlı `cargo test --locked keyring_round_trip -- --ignored` denemesi sistem anahtarlığında tek bir rastgele test kaydı oluşturur, okur ve siler.

## Lisans

Apache 2.0 · [LICENSE](LICENSE) · [NOTICE](NOTICE) · [Open Sans](ui/basic/font/open-sans/LICENSE.txt)

Ozden Transfer’i Buğra Özden, OpenAI Codex desteğiyle geliştirdi. OzdenUI bileşenlerinin ve Tauri şablonunun geliştirilmesinde Claude Code kullanıldı.

Sağ üstteki bilgi düğmesi **Ozden Transfer Hakkında** penceresini açar. **Lisanslar** bölümünde [bileşenlerin lisanslarını](THIRD-PARTY-NOTICES.txt) çevrimdışı okuyabilirsin. Bağımlılıklar değiştiğinde proje kökünde `cargo fetch --locked` ve ardından `python3 tools/make-notices.py` çalıştır.
