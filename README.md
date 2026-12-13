# Ozden FTP

Buğra Özden’in basic.js ve OzdenUI Minimal ile geliştirdiği küçük masaüstü FTP istemcisi. Dosya işlemlerini Tauri 2 üzerinden Rust yürütür. Uygulama, sistemin açık veya koyu temasını ve Türkçe ya da İngilizce dilini açılışta seçer.

## Başlangıç

1. Sunucu adı, port, kullanıcı adı ve parolayı gir. Adres alanına yalnızca sunucu adını yaz. Örneğin `ftp.example.com`.
2. Varsayılan FTPS seçeneği port 21 üzerinde açık TLS kullanır. Sunucunun sertifikası doğrulanamazsa bağlantı durur. Düz FTP seçildiğinde parola ve dosyalar şifresiz gider. Uygulama bunun için onay ister.
3. Solda bilgisayardaki, sağda sunucudaki klasörü aç. Bir klasöre girmek için çift tıkla veya seçip Enter'a bas. Yukarı ok bir üst klasöre çıkar. Sol paneldeki klasör düğmesi sistemin klasör seçicisini açar.
4. Göndereceğin dosyayı soldan seçip **Yükle** düğmesine bas. İndirmek için dosyayı sağdan seçip **İndir** düğmesine bas. Hedef, karşı panelde açık olan klasördür. Aynı ad varsa uygulama üzerine yazmadan önce sorar.
5. Artılı klasör düğmesi yeni klasör açar. Seçili dosya veya klasörü sağ tıkla ya da üç nokta menüsünü aç. Silme kalıcıdır. Yalnızca dosyalar ve boş klasörler silinebilir.

Parola saklanmaz. Durumu, aktarılan boyutu ve hataları pencerenin altından izleyebilirsin. Dosya filtreleri yalnızca açık klasörde çalışır.

## Sınırlar

- İlk sürüm pasif FTP ve explicit FTPS ile tek seferde bir dosya aktarır. SFTP, implicit FTPS, klasör aktarımı ve kayıtlı profiller [sonraki aşamalarda](plan.md) değerlendirilecek.
- Aktarımlar geçici dosyaya yazılır. Sunucuda yükleme için dosya oluşturma ve yeniden adlandırma yetkisi gerekir. Var olan hedefin üzerine yeniden adlandırmayı reddeden sunucularda işlem durur. Bağlantı koparsa sunucuda bir `ozden-….part` dosyası kalabilir.
- Sembolik bağlantılar ve desteklenmeyen adlar listede atlanır. Sunucu listesinin tamamı okunamazsa yeni yüklemeler durabilir. Sunucunun MLSD desteği yoksa LIST denenir.
- Uygulama aktarım sırasında açık kalmalı. Kesilirse aktarımı baştan başlat.

## Geliştirme

Rust, Tauri 2'nin işletim sistemi bağımlılıkları ve paketleme için Tauri CLI gerekir. Proje kökünde çalıştır.

```sh
cargo run --locked
```

macOS uygulama paketi için aşağıdaki komutu kullan.

```sh
cargo tauri build --bundles app -- --locked
```

Çıktı `target/release/bundle/macos/Ozden FTP.app` altında oluşur. Yerel derleme Apple dağıtım imzası taşımaz.

- `ui/` altında arayüz, basic.js, Open Sans ve kullanılan OzdenUI bileşenleri bulunur. Arayüz için npm veya derleyici gerekmez. Tarayıcıda açılan HTML dosyası tek başına bilgisayara veya sunucuya erişemez.
- `src-tauri/src/main.rs` pencereyi, IPC komutlarını ve oturumu yönetir. `files.rs` yerel işlemleri ve suppaftp üzerinden aktarımları gerçekleştirir.
- `checks/` içindeki denemeler geçici dizinler ve yalnızca bu bilgisayardan erişilen sunucular kullanır. Python 3 ve OpenSSL gerekir.

```sh
cargo test --locked local_files
python3 -m pip install --target .checks/python pyftpdlib pyOpenSSL
PYTHONPATH=.checks/python python3 checks/server.py
PYTHONPATH=.checks/python python3 checks/server.py --window
```

İlk Python denemesi FTP ile FTPS üzerinde dosya içeriğini ve hata durumlarını denetler. İkincisi gerçek Tauri penceresinde FTP aktarımı yapar ve pencereyi kapatır. Test sertifikasına yalnızca geçici Rust test bağlantısı güvenir. Sistem sertifika deposu değişmez.

## Lisans

Apache 2.0 · [LICENSE](LICENSE) · [NOTICE](NOTICE) · [Open Sans](ui/basic/font/open-sans/LICENSE.txt)

Geliştirmede OpenAI Codex kullanıldı.
