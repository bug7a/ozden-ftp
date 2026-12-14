# Ozden Transfer 0.3.2 hata raporu (Claude)

13 Aralık 2026 · macOS arm64 · İncelenen sürüm `142fcdb`

**Durum (14 Aralık 2026):** 13 hatanın hepsi düzeltildi, her birine bir deneme eklendi ([plan.md](plan.md), "Claude hata raporu düzeltmeleri"). 13. hatanın önerisi (`rightPadding: 10`) simgeyi kımıldatmıyordu; simge alanın sol kutusunun sağ boşluğu kaldırılarak yerine kondu. 1. hata TLS 1.2 ile çözüldü. Aşağıdaki satır numaraları düzeltmeden önceki `142fcdb` sürümüne göre. Codex'in 0.3.1'de düzelttiği beş hata ([hata-raporu.md](hata-raporu.md)) burada yok.

Denemeler uygulamanın ayrı bir kopyasında, bu Mac'te çalışan deneme sunucularıyla yapıldı. İnternetteki gerçek bir sunucu denenmedi. "Düzeltme" satırları öneridir, hiçbiri uygulanıp denenmedi.

## Liste

| # | | Kullanıcı ne yaşıyor | Yer | Düzeltmenin büyüklüğü |
|---|---|---|---|---|
| 1 | 🔴 | Bazı sunuculara FTPS ile (varsayılan seçenek) hiç bağlanamıyor | [files.rs:174](src-tauri/src/files.rs#L174) | Çok dosya |
| 2 | 🔴 | Sunucudaki dosyanın üzerine yazınca dosyanın izinleri değişiyor; gizli bir dosya herkese açılabiliyor | [files.rs:402](src-tauri/src/files.rs#L402), [sftp.rs:189](src-tauri/src/sftp.rs#L189) | Her protokolde bir işlev |
| 3 | 🟠 | İçinde sembolik bağlantı olan bir sunucu klasörüne FTP / FTPS ile yeni dosya yükleyemiyor | [files.rs:344](src-tauri/src/files.rs#L344) | Bir işlev |
| 4 | 🟠 | exFAT USB belleğe veya SD karta yeni dosya indiremiyor | [files.rs:448](src-tauri/src/files.rs#L448) | Bir işlev |
| 5 | 🟠 | İndirdiği dosyaları yalnızca kendi hesabı okuyabiliyor; betikler çalışmaz oluyor | [download.rs:55](src-tauri/src/download.rs#L55) | Bir işlev |
| 6 | 🟠 | Çok sayıda küçük dosya FTP ile çok yavaş aktarılıyor | [batch.rs:240](src-tauri/src/batch.rs#L240), [batch.rs:322](src-tauri/src/batch.rs#L322) | Çok dosya |
| 7 | 🟡 | Sunucuda yer bitince "bağlantı koptu" görüyor | [files.rs:394](src-tauri/src/files.rs#L394) | Bir işlev |
| 8 | 🟡 | Bazı sunucularda listede aslında olmayan "total 24" adlı bir dosya görüyor | [files.rs:256](src-tauri/src/files.rs#L256) | Birkaç satır |
| 9 | 🟡 | Bağlantı kurulamayınca parolayı yeniden yazması gerekiyor | [sites.js:257](ui/sites.js#L257) | Birkaç satır |
| 10 | 🟡 | Onay pencerelerinde satırlar birbirine yapışıyor | [dialog.js:706](ui/comp/dialog.js#L706) | Bir satır |
| 11 | 🟡 | Mac'te bir dosyanın adında yalnızca büyük / küçük harfi değiştiremiyor | [files.rs:314](src-tauri/src/files.rs#L314) | Bir işlev |
| 12 | 🟡 | "Protocol" yazısı ortada, öteki alan adları solda | [view.js:106](ui/view.js#L106) | Bir satır |
| 13 | 🟡 | Parola alanındaki göz simgesi sağ kenardan uzak | [view.js:88](ui/view.js#L88) | Bir satır |

## Ayrıntılar

### 1. 🔴 FTPS, TLS oturumunun sürdürülmesini isteyen sunucularda çalışmıyor

- **Ne oluyor:** Bazı sunucular, veri bağlantısının giriş yapılan TLS oturumunu sürdürmesini şart koşar. vsftpd'de bu ayarın adı `require_ssl_reuse`. Uygulama her veri bağlantısında yeni bir oturum açıyor. Giriş başarılı oluyor, ilk klasör listesi reddediliyor. Liste bağlanmanın parçası olduğu için bağlantı tümüyle başarısız oluyor.
- **Neden ciddi:** Mesaj yanlış yeri gösteriyor: "Server refused the operation. Check permissions and the file name." Kullanıcı çareyi şifresiz FTP'ye geçmekte bulabilir.
- **Kanıt:** Oturumu şart koşan küçük bir FTPS sunucusunda (TLS 1.2) sunucu `session_reused: False` gördü ve listeyi reddetti. Oturumu sürdüren Python `ftplib` aynı sunucudan listeyi aldı. Şart kaldırılınca uygulama da çalıştı. Kullanılan `native-tls` 0.2.18'in kodunda oturumu sürdüren bir yol bulunamadı.
- **Sınırı:** Gerçek bir vsftpd veya ProFTPD ile denenmedi. Bu şartın vsftpd'de varsayılan olarak açık olduğu bilgisi web aramasından geliyor ([Red Hat](https://access.redhat.com/solutions/548573), [rclone forumu](https://forum.rclone.org/t/ftp-problem-ssl-session-reuse-required/24844)).
- **Düzeltme:** Oturumu sürdürebilen bir TLS katmanına geçmek (Ex: rustls veya openssl). O zamana kadar en azından nedeni söyleyen bir mesaj göstermek.

### 2. 🔴 Üzerine yazılan sunucu dosyasının izinleri değişiyor

- **Ne oluyor:** Yükleme yeni bir `.part` dosyası açıyor, sonra onu eski dosyanın yerine koyuyor. Eski dosyanın izinleri yeni dosyaya geçmiyor.
- **Kanıt:** FTP (pyftpdlib) ve SFTP (AsyncSSH) üzerinde `config.php` 600'dan 644'e geçti: parola içeren bir dosyayı sunucudaki öteki hesaplar da okuyabilir. `tool.sh` 755'ten 644'e geçti: betik artık çalışmaz.
- **Düzeltme:** Eski dosyanın iznini okuyup yer değiştirmeden önce yeni dosyaya vermek. SFTP'de `setstat`, FTP'de sunucu destekliyorsa `SITE CHMOD`. Destek yoksa kullanıcıyı uyarmak.

### 3. 🟠 Sembolik bağlantı olan klasöre yeni dosya yüklenemiyor (FTP / FTPS)

- **Ne oluyor:** Listede atlanan tek bir satır bile varsa yeni adla yükleme duruyor: "Cannot verify the destination. The listing is incomplete." Sembolik bağlantılar her zaman atlanan satır sayılıyor. Paylaşımlı sunucularda ana klasörde sık sık böyle bir bağlantı bulunur (Ex: `www` → `public_html`).
- **Kanıt:** İçinde bir sembolik bağlantı olan klasöre `LIST` kullanan sunucuda yükleme bu mesajla reddedildi. `MLSD` listesinde bağlantı satırlarının atlandığı yalnızca ayrıştırıcı düzeyinde görüldü. SFTP'de bu sorun yok.
- **Bilinen yanı:** README bunu bir sınır olarak yazıyor. Bağlantılı klasörler pencerede de görünmüyor, içlerine girilemiyor.
- **Düzeltme:** Adı okunabilen bağlantıyı "okunamayan satır" saymamak. Yalnızca aynı ad bir bağlantıya aitse yüklemeyi durdurmak.

### 4. 🟠 exFAT diske yeni dosya indirilemiyor

- **Ne oluyor:** Dosya tümüyle iniyor, son adımda "Check the local path, permissions and available space." hatası çıkıyor. Oysa yolda, izinde ve boş alanda sorun yok.
- **Kanıt:** exFAT bir disk görüntüsünde yeni dosya bu hatayı verdi. Var olan bir dosyanın üzerine yazmak çalıştı.
- **Neden:** Son adım "aynı ad varsa üzerine yazma" diyen özel bir taşıma kullanıyor (`persist_noclobber`). exFAT bunu desteklemiyor.
- **Düzeltme:** Disk bu taşımayı desteklemiyorsa hedefi "yalnızca yoksa oluştur" ile açıp içine kopyalamak.

### 5. 🟠 İndirilen dosyaların izni 600 oluyor

- **Kanıt:** İndirilen dosya 600 izniyle geldi; aynı klasörde bir programın açtığı normal dosya 644. İzni 755 olan yerel bir betiğin üzerine indirince betik 600 oldu.
- **Etkisi:** Başka bir hesapla çalışan yerel web sunucusu dosyayı okuyamaz, betik çalışmaz.
- **Neden:** `NamedTempFile::new_in` dosyayı 600 ile açıyor ve izin sonradan ayarlanmıyor.
- **Düzeltme:** Yeni dosyaya sistemin normal iznini, üzerine yazılan dosyaya eskisinin iznini vermek.

### 6. 🟠 Çok sayıda küçük dosya FTP ile çok yavaş

- **Kanıt:** İki klasör derindeki 1 baytlık 10 dosya için sunucuya 420 komut gitti (dosya başına 42) ve dosya başına 13 veri bağlantısı açıldı. Her komuta 40 ms gecikme konunca 10 dosya 18,9 saniye sürdü. Deneme sunucusunda `MLSD` yoktu; varsa komut sayısı daha az olur.
- **Neden:** Her dosyada baştan başlanıyor ve yoldaki bütün klasörler yeniden listeleniyor.
- **Düzeltme:** Aynı klasördeki dosyalar arasında listeyi ve bulunulan klasörü saklamak. Üzerine yazma kontrolü zayıflamamalı.

### 7. 🟡 Kota dolunca "bağlantı koptu" deniyor

- **Kanıt:** Deneme sunucusu yüklemenin ortasında "552 Disk quota exceeded." cevabını verdi. Uygulama "Connection lost. Reconnect to the server." dedi ve oturumu kapattı.
- **Neden:** Gönderme yarıda kalınca işlev, sunucunun cevabını okumadan dönüyor.
- **Düzeltme:** Gönderme hatasında önce sunucunun cevabını okumak, 552 ve 452 için "Sunucuda yer kalmadı" mesajını göstermek.

### 8. 🟡 Listenin "total 24" satırı dosya sanılıyor

- **Ne oluyor:** Bazı FTP sunucuları `LIST` cevabının başına `ls -l` çıktısındaki "total 24" satırını koyar. Uygulama bunu "total 24" adlı bir dosya olarak gösteriyor.
- **Kanıt:** Bu satırı gönderen deneme sunucusunda görünen dosyalar `total 24` ve `a.txt` oldu. `MLSD` destekleyen sunucularda sorun çıkmaz.
- **Düzeltme:** `LIST` cevabında `total <sayı>` biçimindeki ilk satırı atlamak ve okunamayan satır saymamak.

### 9. 🟡 Bağlantı kurulamayınca parola siliniyor

- **Kanıt:** Sunucu adı yanlış yazılınca durum çubuğunda "Cannot reach the server…" çıktı ve parola alanı boşaldı. Alan, bağlantı denenmeden önce temizleniyor.
- **Düzeltme:** Parolayı bağlantı kurulduktan sonra temizlemek. Başarısız olursa yerinde bırakmak.

### 10. 🟡 Onay pencerelerinde satırlar yapışık

- **Kanıt:** Aynı ad penceresinde "index.html Source · 13 Dec 2026, 17:21 Destination · 12 Dec 2026, 02:21" tek paragraf olarak görünüyor. Silme sorusunda klasör yolu ile dosya adı yan yana geliyor: "Server · /public_html robots.txt".
- **Yerler:** [app.js:195](ui/app.js#L195), [queue.js:145](ui/queue.js#L145), [queue.js:306](ui/queue.js#L306), [sites.js:213](ui/sites.js#L213), [sites.js:267](ui/sites.js#L267). Son satır sunucu anahtarının doğrulandığı pencere; orada parmak izinin ayrı satırda durması önemli.
- **Düzeltme:** Mesaj yazısında `whiteSpace: "normal"` yerine `"pre-line"`. `ui/comp/dialog.js` bir kopya; değişiklik OzdenUI'daki asıl dosyada da yapılmalı.

### 11. 🟡 Mac'te yalnızca harf büyüklüğü değiştirilemiyor

- **Kanıt:** `index.html` → `Index.html` denemesi "An item with that name already exists." verdi.
- **Neden:** Mac diski iki adı aynı sayıyor ve kontrol, dosyanın kendisini buluyor.
- **Düzeltme:** Bulunan dosya yeniden adlandırılan dosyanın kendisiyse devam etmek.

### 12. 🟡 "Protocol" yazısı ortada

- **Kanıt:** Üst çubukta Host, Port, Username ve Password yazıları alanın solunda, Protocol ortasında duruyor.
- **Düzeltme:** Yazıyı tutan gruba `align: "left top"` vermek.

### 13. 🟡 Göz simgesi kenardan uzak

- **Kanıt:** 1120 px genişlikte parola alanı 972 px'te, simge 942 px'te bitiyor: arada 30 px boşluk var.
- **Düzeltme:** `rightPadding: 32` yerine öteki alanlardaki gibi 10. Yazının simgenin altına girmediği kontrol edilmeli.

## Geri alınan bulgu

İlk konuşmada "Boyut sütunu yanlış sıralıyor" denmişti. **Bu yanlıştı.** Dosya listelerinde sütun başlıkları tıklanabilir değil, yani kullanıcı sütuna göre sıralama yapamıyor. Yanlış sıra, yalnızca tablonun `sortBy()` işlevi elle çağrılınca çıkmıştı. Sıralama ileride eklenirse boyut ve tarih sayı olarak sıralanmalı; şu an tabloya biçimlenmiş yazı veriliyor ([app.js:93](ui/app.js#L93)).

## Gösterilemedi

- ProFTPD'nin de 1. hatadaki şartı varsayılan olarak koyup koymadığı doğrulanamadı.
- "total" satırını bugün hangi sunucuların gönderdiği araştırılmadı.

## Bakıldı, hata bulunmadı

- Sağ tık önce farenin altındaki satırı seçiyor, Shift+F10 menüyü açıyor, Tab bütün düğmelere ulaşıyor.
- Seçim başka bir klasöre taşınmıyor. Satırı sürükleyip sunucuya bırakmak çalışıyor.
- Sunucudan gelen yazılar HTML olarak yorumlanmıyor.
- Arayüzdeki her yazının Türkçesi var, sayfa hata vermiyor.

## Denenmeyenler

- Windows ve Linux.
- Finder'dan dosya bırakmak.
- Uzun süre boşta kalan bağlantı.
- Sunucunun soru sorarak yaptığı SSH girişi (keyboard-interactive).
