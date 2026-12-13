# Ozden FTP

13 Aralık 2026 · Buğra Özden · Apache 2.0

Amaç, bir web sitesinin dosyalarını bilgisayar ile sunucu arasında taşımayı kolaylaştırmak. İlk sürümün ölçütü, kullanıcının bir sunucuya bağlanıp dosya yükleyebilmesi, aynı dosyayı başka bir klasöre indirebilmesi ve sonucu görebilmesi. Sık kullanılan işlemler tek pencerede kalır.

## 1. İlk kullanılabilir sürüm · 0.1

- **Bağlantı** — Sunucu, port, kullanıcı adı ve parola. Varsayılan seçenek port 21 üzerinde açık TLS ile FTPS. Düz FTP seçildiğinde şifresiz bağlantı uyarısı göster. Parolayı kaydetme.
- **Gezinme** — Solda bilgisayar, sağda sunucu. Klasörleri önce göster. Ad, boyut ve tarih sütunları ekle. Klasörü çift tıklamayla aç, üst klasöre dön, yenile ve bilgisayarda klasör seç.
- **Aktarım** — Seçilen dosyayı karşı panelde açık olan klasöre yükle veya indir. Hedefte aynı ad varsa onay iste. Tek seferde bir dosya aktar, ilerlemeyi ve sonucu göster. Yarım kalan indirmeyi bitmiş dosya olarak gösterme.
- **Düzenleme** — İki tarafta klasör oluştur, yeniden adlandır, onayla dosya veya boş klasör sil. Dolu klasörleri topluca silme.
- **Sade arayüz** — Ozden DB ile aynı Tauri 2 şablonu, Rust arka ucu, basic.js ve OzdenUI Minimal. Sistem temasını ve Türkçe/İngilizce metinleri destekle.
- **Kontrol** — Yerel test sunucusunda bağlantı, gezinme, iki yönlü ikili aktarım, çakışma ve hata durumlarını dene. Arayüzü iki dilde ve iki temada incele. Gerçek sunucu bilgilerini testlere yazma.

Bu kapsam günlük tek dosya işi için yeterli. Aşağıdaki adımlar ilk sürümden ayrı geliştirilir.

## 2. Sık kullanılan bağlantılar

- Site yöneticisi, adlandırılmış profiller, son klasörler ve yer imleri.
- İsteğe bağlı parola saklama için işletim sisteminin anahtarlığı.
- SFTP desteği, sunucu anahtarını doğrulama ve anahtar dosyasıyla oturum açma.

## 3. Toplu aktarım

- Çoklu seçim, sürükle bırak ve iç içe klasörleri taşıma.
- Sıralı kuyruk, iptal, yeniden deneme, hız ve kalan süre.
- Çakışmalarda atla, adını değiştir, yeniyse kopyala seçenekleri. Kesintiden devam için önce sunucu desteğini ve dosya tutarlılığını denetle.

## 4. Olgunlaştırma

- İsteğe bağlı filtreler, dizin karşılaştırma ve değişiklikleri uygulamadan önce önizleme.
- Büyük dizinlerde performans, klavye erişimi, bağlantı kopması ve farklı sunucu yazılımlarıyla test.
- macOS, Windows ve Linux paketlerini ayrı doğrula. Dağıtım öncesinde lisans bildirimlerini tamamla.

## Kararlar

- 2026-12-13 — Bağımsız yerel Git deposu kullan. GitHub bağlantısı sonraya kalacak.
- 2026-12-13 — Dosya içeriklerini Rust tarafında akış halinde taşı. Arayüze yalnızca liste, durum ve ilerleme gönder. Büyük dosyalar web görünümünün belleğini doldurmasın.
- 2026-12-13 — Dosya adlarını iki panelde ayrı ayrı filtrele. Kullanıcı klasör değiştirdiğinde önceki filtre temizlensin.
- 2026-12-13 — Yüklemeyi geçici bir sunucu adına, indirmeyi hedef klasörde geçici bir dosyaya yap. Aktarım tamamlanınca asıl ada geçir. Böylece başarısız aktarım mevcut içeriği bozmaz.

## 0.1 doğrulama kaydı · 2026-12-13

- Yerel klasör ekleme, ad değiştirme, dolu klasör silme engeli ve geçersiz adlar denetlendi.
- Yerel FTP sunucusunda LIST, FTPS sunucusunda MLSD ile gezinme ve 600.001 baytlık ikili dosya aktarımı denendi. Çakışma, üzerine yazma, bulunamayan dosya ve güvenilmeyen sertifika denetimleri geçti.
- macOS Tauri penceresinden 262.144 baytlık dosya yüklendi ve başka klasöre indirildi. İki dosya bayt bayt aynıydı.
- Chrome üzerinde örnek verilerle Türkçe açık ve İngilizce koyu tema incelendi. Genel erişime açık sunucular, Windows ve Linux henüz denenmedi.
- macOS arm64 uygulama paketi oluşturuldu. Yerel imza denetimi geçti. Apple dağıtım onayı alınmadı.
