# Ozden FTP

Buğra Özden’in basic.js ve OzdenUI Minimal ile geliştirdiği küçük masaüstü FTP istemcisi. Dosya işlemlerini Tauri 2 üzerinden Rust yürütür. Uygulama, sistemin açık veya koyu temasını ve Türkçe ya da İngilizce dilini açılışta seçer.

## Başlangıç

1. Sunucu adı, port, kullanıcı adı ve parolayı gir. Adres alanına yalnızca sunucu adını yaz. Örneğin `ftp.example.com`.
2. Varsayılan FTPS seçeneği port 21 üzerinde açık TLS kullanır. Sunucunun sertifikası doğrulanamazsa bağlantı durur. Düz FTP seçildiğinde parola ve dosyalar şifresiz gider. Uygulama bunun için onay ister.
3. Solda bilgisayardaki, sağda sunucudaki klasörü aç. Bir klasöre girmek için çift tıkla veya seçip Enter'a bas. Yukarı ok bir üst klasöre çıkar. Sol paneldeki klasör düğmesi sistemin klasör seçicisini açar.
4. Göndereceğin dosyayı soldan seçip **Yükle** düğmesine bas. İndirmek için dosyayı sağdan seçip **İndir** düğmesine bas. Hedef, karşı panelde açık olan klasördür. Aynı ad varsa uygulama üzerine yazmadan önce sorar.
5. Artılı klasör düğmesi yeni klasör açar. Seçili dosya veya klasörü sağ tıkla ya da üç nokta menüsünü aç. Silme kalıcıdır. Yalnızca dosyalar ve boş klasörler silinebilir.

Durumu, aktarılan boyutu ve hataları pencerenin altından izleyebilirsin. Dosya filtreleri yalnızca açık klasörde çalışır.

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

- 0.2 sürümü pasif FTP, explicit FTPS ve SFTP ile tek seferde bir dosya aktarır. Implicit FTPS desteği yoktur. Çoklu dosya ve klasör aktarımı [üçüncü aşamada](plan.md) planlanıyor.
- Aktarımlar geçici dosyaya yazılır. Sunucuda yükleme için dosya oluşturma ve yeniden adlandırma yetkisi gerekir. Var olan hedefin üzerine yeniden adlandırmayı reddeden sunucularda işlem durur. Bağlantı koparsa sunucuda bir `ozden-….part` dosyası kalabilir.
- Sembolik bağlantılar ve desteklenmeyen adlar listede atlanır. Sunucu listesinin tamamı okunamazsa yeni yüklemeler durabilir. Sunucunun MLSD desteği yoksa LIST denenir.
- Uygulama aktarım sırasında açık kalmalı. Kesilirse aktarımı baştan başlat.

## Geliştirme

Rust, Perl, C derleyicisi, Tauri 2'nin işletim sistemi bağımlılıkları ve paketleme için Tauri CLI gerekir. Proje kökünde çalıştır.

```sh
cargo run --locked
```

macOS uygulama paketi için aşağıdaki komutu kullan.

```sh
cargo tauri build --bundles app -- --locked
```

Çıktı `target/release/bundle/macos/Ozden FTP.app` altında oluşur. Yerel derleme Apple dağıtım imzası taşımaz.

- `ui/` altında arayüz, basic.js, Open Sans ve kullanılan OzdenUI bileşenleri bulunur. Arayüz için npm veya derleyici gerekmez. Tarayıcıda açılan HTML dosyası tek başına bilgisayara veya sunucuya erişemez.
- `src-tauri/src/main.rs` pencereyi, IPC komutlarını ve oturumu yönetir. `files.rs` yerel işlemleri ve suppaftp üzerinden aktarımları gerçekleştirir. `sftp.rs` SSH bağlantısını ve SFTP işlemlerini, `sites.rs` profil ve anahtarlık kayıtlarını yönetir.
- `checks/` içindeki denemeler geçici dizinler ve yalnızca bu bilgisayardan erişilen sunucular kullanır. Python 3 ve OpenSSL gerekir.

```sh
cargo test --locked local_files
cargo test --locked profile_round_trip
python3 -m pip install --target .checks/python pyftpdlib pyOpenSSL
PYTHONPATH=.checks/python python3 checks/server.py
PYTHONPATH=.checks/python python3 checks/server.py --window
python3 -m pip install --target .checks/ssh asyncssh bcrypt
PYTHONPATH=.checks/ssh python3 checks/sftp.py
```

İlk Python denemesi FTP ile FTPS üzerinde dosya içeriğini ve hata durumlarını denetler. İkincisi gerçek Tauri penceresinde FTP aktarımı yapar ve pencereyi kapatır. Test sertifikasına yalnızca geçici Rust test bağlantısı güvenir. Sistem sertifika deposu değişmez.

SFTP denemesi geçici bir sunucuda parola ve parola korumalı anahtar dosyasıyla aktarım yapar. İsteğe bağlı `cargo test --locked keyring_round_trip -- --ignored` denemesi sistem anahtarlığında tek bir rastgele test kaydı oluşturur, okur ve siler.

## Lisans

Apache 2.0 · [LICENSE](LICENSE) · [NOTICE](NOTICE) · [Open Sans](ui/basic/font/open-sans/LICENSE.txt)

Geliştirmede OpenAI Codex kullanıldı.
