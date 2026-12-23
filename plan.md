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
- 2026-12-14 — FTPS için native-tls yerine rustls (ring) ve sistemin sertifika deposu (rustls-platform-verifier). Veri bağlantıları girişin TLS oturumunu sürdürür; vsftpd bunu varsayılan olarak ister. TLS 1.2 ile sınırlı: rustls bir TLS 1.3 biletini bir kez kullanır ve yükleme sunucunun yeni biletini okumaz, birkaç yüklemeden sonra sunucu reddeder.
- 2026-12-14 — Üzerine yazılan dosya izinlerini korur: SFTP `setstat`, FTP `SITE CHMOD` (izin listede görünüyorsa). Korunamazsa eski dosya yerinde kalır ve Farklı kaydet önerilir; gizli bir dosya sessizce herkese açılmaz.
- 2026-12-16 — Windows'ta da SFTP için OpenSSL: her sistemde aynı anahtarlar ve sunucular çalışır. Bedeli daha büyük bir Windows programı.
- 2026-12-19 — SourceForge'da yalnız son sürüm ve yalnız dosyalar: kod, hata kayıtları ve destek GitHub'da kalır (iki yerde ayrı topluluk olmasın). Ayrıntı: "SourceForge · 2026-12-19".

## 0.1 doğrulama kaydı · 2026-12-13

- Yerel klasör ekleme, ad değiştirme, dolu klasör silme engeli ve geçersiz adlar denetlendi.
- Yerel FTP sunucusunda LIST, FTPS sunucusunda MLSD ile gezinme ve 600.001 baytlık ikili dosya aktarımı denendi. Çakışma, üzerine yazma, bulunamayan dosya ve güvenilmeyen sertifika denetimleri geçti.
- macOS Tauri penceresinden 262.144 baytlık dosya yüklendi ve başka klasöre indirildi. İki dosya bayt bayt aynıydı.
- Chrome üzerinde örnek verilerle Türkçe açık ve İngilizce koyu tema incelendi. Genel erişime açık sunucular, Windows ve Linux henüz denenmedi.
- macOS arm64 uygulama paketi oluşturuldu. Yerel imza denetimi geçti. Apple dağıtım onayı alınmadı.

## 0.2 uygulama adımları · 2026-12-13

- Bağlantı çubuğuna site seçimi ekle. Profil kaydında parola tutma seçeneği kapalı başlasın. Parola isteyen kullanıcı için yalnızca sistem anahtarlığını kullan.
- Her site için son yerel ve uzak klasör çiftini hatırla. Aynı siteye ait adlandırılmış yer imleriyle iki klasöre birlikte dön.
- SFTP için ilk bağlantıda SHA-256 parmak izini göster. Onaylanan sunucu anahtarını adres ve porta bağla. Anahtar değişirse oturumu durdur. Parola veya kullanıcının seçtiği özel anahtar dosyasıyla bağlan.
- Yalıtılmış sunucularda ve gerçek pencerede doğrula. GitHub bağlantısını sonraya bırak.

## 0.2 doğrulama kaydı · 2026-12-13

- Yerel SFTP sunucusunun parmak izi sunucunun ürettiği değerle eşleşti. Parolayla yüklenen 262.144 baytlık dosya, parola korumalı Ed25519 anahtarıyla açılan ikinci oturumda indirildi. İçerik eşleşti. Klasör açma, yeniden adlandırma, silme ve çakışma denetimleri geçti.
- macOS Anahtarlığı geçici kayıt denemesi geçti. Parola profil dosyasında yoktu. Değiştirilmiş portla yapılan isteğe parola verilmedi. Test kaydı kaldırıldı.
- Gerçek Tauri penceresinde profil kaydetme, seçme, FTP aktarımı, yeniden bağlantı, son klasörleri geri yükleme, yer imine dönme ve profil silme doğrulandı.
- Yerel FTP ve FTPS aktarım testleri yeniden geçti. Chrome üzerinde örnek verilerle 1120 × 660 Türkçe açık ve 920 × 510 İngilizce koyu tema kontrol edildi.
- Sonraki adım 3. aşama. Genel erişime açık sunucu, Windows ve Linux denemeleri henüz yapılmadı.
- macOS arm64 için 0.2.0 paketi üretildi. Yerel imza doğrulandı. Apple dağıtım onayı alınmadı.

## 0.3 uygulama adımları · 2026-12-13

- İki tabloda çoklu seçim ve paneller arası sürükle bırak ekle. Aktarım bir kopyalama işlemidir. Kaynakta dosya silme. Klasörleri alt dizinleriyle aç, boş klasörleri de oluştur.
- Sıralı kuyruğu işlem başlayınca göster. İptali dosya yazımı sırasında da işle. Başarısız veya iptal edilenleri aynı sunucu ve klasörlerde yeniden dene.
- Aynı adlı dosyalarda atlama, yeni ad verme, yalnızca kaynak daha yeniyse kopyalama ve üzerine yazma seçeneklerini sun.
- İndirme kesintisinde aynı dosyayı tanımlayan bilgileri ve geçici kopyayı doğrula. Sunucu izin veriyorsa kaldığı yerden sürdür. Doğrulanamayan aktarımı baştan başlat.

## 0.3 doğrulama kaydı · 2026-12-13

- Yerel FTP, FTPS ve SFTP sunucularında klasör ve boş alt klasör aktarımı, iptal, hedefi koruma, atlama, farklı adla indirme ve tarih karşılaştırması denendi.
- 600.001 baytlık örneğin ilk 200.000 baytıyla yarım indirme oluşturuldu. Üç protokolde de sunucudan devam edildi. Tamamlanan dosya kaynakla bayt bayt eşleşti. Ayrı birim testinde bozuk geçici kopya ve değişmiş kaynak denetlendi. Ağ bağlantısı fiziksel olarak kesilmedi.
- macOS Tauri penceresinde filtreli çoklu seçim, paneller arasında sürükleme, iki yönlü klasör aktarımı, çakışmada iptal, yeniden deneme ve varsayılan atlama doğrulandı. Dışarıdan bırakma için uygulamaya dosya yolu verildi. Finder üzerinden elle sürükleme denenmedi.
- Chrome üzerinde örnek kuyrukla 1120 × 660 Türkçe açık ve 920 × 510 İngilizce koyu tema incelendi. Rust testleri, biçim denetimi, Clippy ve JavaScript sözdizimi denetimi geçti.
- macOS arm64 için 0.3.0 paketi üretildi. Yerel imza denetimi geçti. Apple dağıtım onayı alınmadı. Genel erişime açık sunucular, Windows ve Linux henüz denenmedi.
- Sonraki adım 4. aşamadaki dizin karşılaştırması ve değişiklik önizlemesi.

## 0.3.7'den sonra: Mac'te deneme ve klavye çerçevesi · 2026-12-23 (sonraki sürümde)

- **0.3.7'nin Mac paketi denendi** (macOS 27.0.1, Apple Silicon): dmg'den kuruldu, gerçek pencere erişilebilirlik arayüzüyle kullanıldı. FTP ve SFTP ile iki yöne 39'ar öğe (Türkçe adlar, boş klasör, 20 MB'lık dosya) birebir aynı gitti; `images` → `Images`, sunucuda ve Mac'te yalnız harf büyüklüğü değişen ad, 300 harflik ad doğru. Sunucular aynı Mac'teydi. FTPS denenmedi: deneme sertifikasına sistemin güvenmesi gerekir. Uygulama boş bir `HOME` ile açıldı, kayıtlı sitelere dokunulmadı.
- **Klavye çerçevesi:** koyu temada açık renkli "Bağlan" düğmesinin çerçevesi zor görülüyordu (düğmeye göre 1,9:1, artık 3:1). `ui/comp/smart-button.js` kitin bugünkü kopyası oldu; o, çerçevenin rengini düğmeye ve zemine göre seçer. Koyu ve açık temada başka hiçbir piksel değişmedi. Kitin öteki dosyaları yenilenmedi.
- İngilizce arayüz tek öğe için "1 items" yazıyordu, artık "1 item" (`itemCount()`, texts.js).
- Denendi: winpc'de pencere denemesi.
- Karar (kullanıcı): bu iki küçük düzeltme için 0.3.8 çıkarılmaz, birkaç iş daha birikince birlikte çıkar. Yayındaki 0.3.7 notunun "denendi" cümlesi Mac denemesine göre düzeltildi.

## 0.3.7 sürümü · 2026-12-23

- Aşağıdaki başlık (`v0.3.7`, `e042d72`). Boyutlar 0.3.6 ile aynı. Site yenilendi (gh-pages `0e6a23b`): sürüm ve önizleme resmi. Sitenin kit kopyaları (`basic/`, `comp/`) bilerek 0.3.6'daki hâlinde kaldı: kitte o sırada kaydedilmemiş bir iş vardı.
- Denendi: winpc'de (Windows 11) son kodla bütün denetimler ve pencere denemesi, 0.3.6'nın üstüne sessiz kurulum ve kurulan pencerenin açılışı; `try-deb.yml`: Ubuntu 22.04 ve 24.04; iki dmg'nin sürümü, kimliği ve imzası; yayındaki dokuz dosyanın bağlantısı.
- Yayından önce denenmedi: Mac paketlerini açmak (sonra denendi, yukarıda; Intel paketi açılmadı), Linux'ta aktarımlar, `.msi`, `.rpm`, AppImage.
- GitHub o gün Mac makinesi bulamadı ("The job was not acquired by Runner"): Apple Silicon işi üç kez düştü, dördüncüde derlendi. Çözümü `gh run rerun <numara> --failed`: aynı etiketten yalnız düşen işi yeniden yapar, taslaktaki öteki dosyalar kalır.

## SFTP'de derin klasörler ve yalnız harf büyüklüğü farklı adlar · 2026-12-23

- **Yavaşlık:** SFTP'de her dosya için yoldaki bütün klasörler baştan listeleniyordu. Artık FTP'deki gibi derindeki klasöre bir kerede girilir (`enter()`, batch.rs ve sftp.rs). 62 ms'lik hatta küçük bir dosya, beş klasör içeride: 2,6 → 0,75 sn; derinlik artık fark etmiyor. Yoldaki bir bağlantı yine reddedilir: sunucunun verdiği gerçek yol istenenle karşılaştırılır (harf büyüklüğü sayılmaz).
- **`images` ve `Images`:** harf büyüklüğünü ayırmayan SFTP sunucusunda içindeki dosyalar reddediliyordu; aynı değişiklik çözdü.
- **Yalnız harf büyüklüğünü değiştiren ad:** böyle sunucularda "Bu adla bir öğe zaten var." deniyordu. Listede yeni ad yoksa bulunan dosya kendisidir. Windows'taki gerçek OpenSSH sade ad değiştirmeyi yine reddediyor, `posix-rename` ile kabul ediyor (winpc'nin sunucusuna soruldu); ret gelince o denenir.
- **Yerelde geçersiz ya da çok uzun ad** artık aynı yanlış nedeni değil, "geçerli bir dosya adı seç" iletisini verir.
- **Mac'te küçültülmüş pencere durmuyor:** WebKit arka plandaki sayfayı durdurabilir diye şüphelenilmişti (`backgroundThrottling`). Bu Mac'te iki kopya 11 dakika küçültülmüş hâlde yan yana gönderdi: bugünkü ayarla 1.600'den çok dosya, durdurma kapalıyken aynı hız. Ayar eklenmedi.
- Denendi (winpc, Windows 11): FTP, FTPS ve SFTP denemeleri, Rust testleri, pencere denemesi. Yeni adımlar eski kodda düşüyor. Denenmedi: gerçek IIS; macOS ve Linux'ta bu düzeltmeler.

## 0.3.6 sürümü · 2026-12-23

- Aşağıdaki dört başlık (`v0.3.6`, `ce26ca8`). Boyutlar 0.3.5 ile neredeyse aynı (`.msi` 5,0 → 5,1 MB, `.deb` 6,0 → 6,1 MB). Site yenilendi (gh-pages `709278d`): sürüm, boyutlar, 0.3.6'nın penceresiyle demo.
- Denendi: winpc'de (Windows 11) son kodla bütün denetimler ve pencere denemesi, 0.3.5'in üstüne sessiz kurulum (tek kayıt, 0.3.6), kurulan uygulamanın penceresi; `try-deb.yml`: Ubuntu 22.04 ve 24.04; iki dmg'nin sürümü ve kimliği; yayındaki dokuz dosyanın bağlantısı.
- **Mac paketi GitHub'ın Mac'inde açıldı** (macOS 15, Apple Silicon, açık ve koyu tema): pencere artık gizli başladığı için hiç açılmamış bir paket yayımlanmadı. Bunun için geçici bir dal kullanıldı ve silindi.
- Denenmedi: macOS ve Linux'ta aktarımlar, Intel dmg'sini açmak, `.msi`, `.rpm`, AppImage.
- Sürüm notunda bilinen bir eksik yazılı: harf büyüklüğünü ayırmayan bir SFTP sunucusunda klasörün adı farklı harflerle duruyorsa içindeki dosyalar reddediliyor.

## FileZilla Server ile deneme, iptal ve bırakılan bağlantılar · 2026-12-23

- winpc'ye FileZilla Server 1.13.2 kuruldu (Chocolatey paketinden, özeti ve imzası doğrulandı) ve uygulama ona karşı denendi: `exercise()` FTP ve FTPS ile, sonra gerçek pencere.
- **Dolu ada geçişi kabul ediyor.** Aşağıdaki maddede "reddeder" diye anılması eski 0.9 sürümünün kaydına dayanıyordu; söz düzeltildi. Reddeden: IIS (Microsoft'un belgesine göre, denenmedi) ve Windows'ta `pyftpdlib`.
- **O gün eklenen kodda bir hata bulundu:** listede görünmeyen bir dosya değiştirilirken eskinin izni `LIST`'ten, yeninin izni `MLSD`'den okunuyordu; FileZilla'nın `MLSD`'sinde izin olmadığı için gereksiz `SITE CHMOD` gidiyor, sunucu tanımayınca yükleme bitmiyordu. Artık ikisi de aynı yoldan okunur (`own_mode()`).
- **İptal edilen indirme:** yalnız 426 yanıtı iptal sayılıyordu; FileZilla 425 der, satır "Başarısız" görünüyordu. Uygulama indirmeyi kendisi bıraktıysa artık onun nedeni geçerli.
- **FTPS'te iptal:** FileZilla, şifreli bağlantı düzgün kapanış iletisiyle (`close_notify`) bırakılınca çoğu kez hiç yanıt vermiyor (80 denemede 41); 20 saniye sonra bağlantı kopmuş sayılıyordu. Soket önce kesilince 80'de 0. `ABOR` seçilmedi: yanıt sayısı sunucuya göre değişir, sonraki komut yanlış yanıtı okuyabilir.
- **Bırakılan öğeler:** aralarında bir bağlantı ya da desteklenmeyen ad varsa hepsi reddediliyordu. Artık listelerdeki gibi atlanır, sayısı onay penceresinde yazar.
- Denendi (winpc): `checks/server.py`, `checks/sftp.py`, Rust testleri, pencere denemesi, FileZilla Server (FTP ve FTPS dörder kez). Denenmedi: IIS, vsftpd, macOS, Linux.

## Windows sunucusunda Değiştir ve listelenmeyen adlar · 2026-12-23

- **Değiştir:** yükleme geçici adla gelir, sonra asıl ada geçer. IIS dolu bir ada geçişi reddeder; Değiştir orada hep "Sunucu işlemi reddetti" ile bitiyordu. Artık ret gelince eski dosya `ozden-….old` adına çekilir, yenisi yerine geçer, eskisi silinir (`rename_over()`, files.rs). İkinci geçiş de reddedilirse eskisi adını geri alır; o da olmazsa ileti eski dosyanın nerede olduğunu söyler. Dolu ada izin veren sunucularda yol aynı kaldı.
- Önce eskisini silmek daha kısaydı, seçilmedi: yenisi yerine geçemezse geriye hiçbir şey kalmazdı. Bedeli: ad, iki komut arasında sunucuda kısa bir an yok; bağlantı tam o anda koparsa eski dosya `.old` adıyla kalır (README, Limits). Ad rastgele, çünkü bir web sunucusu `.old` uzantılı eski bir betiğin kaynağını herkese gösterebilir.
- **Listelenmeyen ad:** vsftpd noktayla başlayanları listelemez; Windows sunucusunda `Index.html` ile listedeki `index.html` aynı dosyadır. Bunlar soru sorulmadan hata veriyordu. Artık yüklemeden önce ad `SIZE` ile sorulur, dosya varsa her zamanki soru çıkar; `LIST <ad>` bağlantıyı ve izinleri söyler (`unlisted()`). `LIST -a` seçilmedi: bazı sunucular `-a`'yı dosya adı sanır. Klasör zaten varsa (`.well-known`) içine yüklenir (`make_folder()`).
- SFTP'de yalnız harf büyüklüğü farkı sorundu (Windows ve macOS sunucuları); aynı düzeltme `sftp.rs`'te.
- Yeni bir dosyada FTP'ye fazladan komut gitmez (`SIZE` zaten soruluyordu), SFTP'ye bir `lstat` gider.
- `checks/server.py` ve `checks/sftp.py` ilk kez Windows'ta çalıştı. İkisi de orada yarıda kalıyordu: biri bu hata yüzünden, gerisi test sunucularının kendi kusurlarından (izin bitleri, `\` ayracı, `pyftpdlib`'in yarıda bırakılan TLS indirmesi).
- Denendi (winpc, Windows 11): FTP, FTPS ve SFTP denemeleri, Rust testleri, pencere denemesi ve hatanın görüldüğü pencere. Yeni adımlar düzeltmesiz kodda düşüyor. Denenmedi: gerçek IIS ve vsftpd; macOS, Linux.

## Uzun adlar ve ipucunun yeri · 2026-12-23

- Yeniden adlandırma, yeni klasör, farklı kaydet, site ve yer imi pencerelerinde 30 harften sonrası yazılmıyordu, uyarı da yoktu: kitin `TextField`'ı kendi başına 30'da durur. `ui/comp/dialog.js` kitin 22 Aralık sürümü oldu, sınırı kaldırır. Site ve yer imi adı 100 harfte durur, çünkü `sites.rs` daha uzununu kabul etmez.
- Duran farenin altına bir düğme gelince (örneğin bir pencere kapanınca) ipucu sol üst köşede çıkıyordu. `ui/comp/tooltip.js` kitin 23 Aralık sürümü oldu.
- Kitin yalnız bu iki dosyası yenilendi; öteki kopyalar ve basic.js (26.12.09) aynı.
- Pencere denemesine iki adım eklendi: ipucunun yeri ve 30 harften uzun adla klasör. İkisi de eski kopyalarla düşüyor. Deneme Windows'u artık `navigator.platform` ile tanır.
- Denendi: winpc'de pencere denemesinin tamamı. Denenmedi: macOS, Linux.

## Açılış rengi ve simgeler · 2026-12-23

- **Açılış:** koyu temada pencere önce beyaz geliyordu; web görünümü sayfası çizilene kadar beyazdır. Pencere artık gizli yapılır (`"visible": false`), sistemin teması sorulur, zemin sayfanın rengine boyanır ve hemen gösterilir (`show_window()`, main.rs). Sayfanın yüklenmesi beklenmez: o yol pencereyi daha da geç gösterirdi. Ozden DB ile aynı yol.
- Ölçüm (winpc, koyu Windows 11, ilk karelerden): 0.3.5 pencere açıldıktan sonra 0,6-1,4 s'ye kadar beyaz; yenisinde dört açılışın hiçbirinde beyaz kare yok, arayüz pencereden 0,3-0,4 s sonra geliyor. Bedeli: sıcak açılışta pencerenin kendisi 0,05-0,35 s yerine 0,4-0,45 s'de görünüyor.
- **Simgeler:** kare, Windows'un `.ico`'sunda ve Linux'un PNG'lerinde alanın yalnız %75-78'ini dolduruyordu; o boşluk macOS'un kuralı. Artık kenardan kenara, köşeleri yuvarlak. `icon.icns` ve `ui/images/logo.png` aynı kaldı. `tools/make-icons.sh` hepsini `logo/ozden-ftp.png`'den yapar.
- Linux'ta pencerenin simgesi `bundle.icon`'un ilk PNG'sidir: 32 px yerine 128 px başa alındı. `build.rs` `icons/` klasörünü izler; cargo yeni simgeyi kendiliğinden fark etmiyordu.
- Denendi (winpc, Windows 11): Rust testleri (8 geçti, 4'ü sunucu, exFAT ya da anahtarlık istediği için atlandı), pencere denemesi, açılış kareleri, başlık çubuğundaki simge. Denenmedi: macOS ve Linux (derlenmedi de), `checks/server.py`'nin sunucu bölümü ve `checks/sftp.py` (aktarım kodu değişmedi), kurulum paketi.

## SourceForge · 2026-12-19

- https://sourceforge.net/projects/ozden-ftp/ (hesap `bug7a`), Buğra'nın isteğiyle ("Başla: 1, 2A, 3, 4"). GitHub'ın içe aktarma aracıyla yalnız sürüm dosyaları alındı; 0.3.5 dışındaki üç klasör silindi (0.3.2 eski "Ozden Transfer" adıyla). Destek bağlantısı GitHub Issues.
- Üç sistemin dosyasının (`x64-setup.exe`, `aarch64.dmg`, `amd64.deb`) SHA-256'sı GitHub'dakiyle aynı. Açıklamanın başında imzasız paketi açma adımları; sonunda README'deki gibi Codex ve Claude Code satırı.
- Kategoriler: FTP Clients, SFTP Clients, Apache 2.0, üç sistem, Beta, İngilizce ve Türkçe. Ekran görüntüleri: `docs/images/window-light.png` ve koyu bir tane (`checks/preview.js`'in örnek verileriyle).
- **Yeni sürümler kendiliğinden gelir** (Buğra'nın "1A" kararı, aynı gün): deponun webhook'u (yalnız Release olayı, gizli anahtarı Buğra yapıştırdı) `sourceforge.net/p/<proje>/files-sf/github_webhook`'a gider; SourceForge'un otomatik kurulumu GitHub'da `write:repo_hook` (bütün depolar) istediği için seçilmedi. Elle seçilen varsayılan indirme dosyaya bağlı kalır, yeni sürüme geçmez: varsayılanlar kaldırıldı, düğmeyi SourceForge kendisi seçer (en yeni `.msi`, `aarch64.dmg`, `.AppImage`). Eski sürüm klasörleri SourceForge'da birikir; silmek isteğe bağlı.

## 0.3.5 sürümü · 2026-12-16

- Aşağıdaki 5 düzeltme (`v0.3.5`, `340f028`). Boyutlar 0.3.4 ile neredeyse aynı. Site yenilendi (gh-pages `db0da10`): "Tanıdığınız sunucular" yazısı değişen anahtarın artık sorulduğunu söyler, demo onayı sorunun bütün metniyle karşılaştırır.
- Denendi: iki dmg'nin sürümü ve kimliği, Apple Silicon olanın penceresi (boş bir ev klasörüyle); winpc'de Windows 11: 0.3.4'ün üstüne sessiz kuruldu (tek kayıt, 0.3.5), pencere açıldı, sonra kaldırıldı; `try-deb.yml`: Ubuntu 22.04 ve 24.04; yayındaki dokuz dosyanın bağlantısı. Denenmedi: Intel dmg'sini açmak, `.msi`, `.rpm`, AppImage.
- Yayımlanan 0.3.5 bu Mac'e (0.3.3'ün yerine) ve winpc'ye kuruldu. Mac'te açıldı, `sites.json` değişmedi.

## İkinci hata taraması ve 5 düzeltme · 2026-12-16

- SFTP: 0.3.4'e geçen Windows kullanıcıları, 0.3.3'te güvendikleri sunucuya giremiyordu ("Sunucu anahtarı değişti"). WinCNG yalnızca RSA anahtarı istiyordu, OpenSSL önce Ed25519 istiyor: aynı sunucunun parmak izi başka. `sites.json` artık anahtarın türünü de tutar (`kinds`) ve önce o tür istenir (OpenSSH gibi); türü yazılmamış eski kayıtta güvenilen anahtar RSA ve ECDSA arasında aranır. Anahtar gerçekten değiştiyse iki parmak izi gösterilir, kullanıcı onaylayınca yenisi kaydedilir; önceden çıkış yolu yoktu. Onay, sorunun bütün metnidir: yeni sunucuya verilen evet, bilinen bir anahtarın yerine geçmez.
- SFTP: izin değiştirmeyi reddeden sunucuda (S3 üzerinde AWS Transfer gibi) hiçbir dosyanın üzerine yazılamıyordu. İzinler zaten aynıysa komut gönderilmez.
- FTP / FTPS: klasörde okunamayan tek bir ad varken yeni yükleme ve yeniden adlandırma duruyordu. Artık yalnızca hiç okunamayan bir satırda geçen ad durdurulur. MLSD'nin `cdir` / `pdir` satırları sayılmaz. LIST'te okunamayan satır artık uydurma bir dosya olarak görünmez (suppaftp'nin `parse()`'ı her satırı ad sayıyordu).
- FTPS: veri bağlantısını TLS kapanış mesajı (`close_notify`) olmadan kapatan sunucuya bağlanılamıyordu. Liste, sunucu "226" deyince; indirme, boyutu da tutunca kabul edilir.
- Pencere: boş yerde sağ tıkın tek seçeneği Reload'dı; bağlantıyı ve kuyruğu siliyordu. Menü yalnızca yazı alanlarında açılır, Windows'un F5 / Ctrl+R tuşları `browserAcceleratorKeys: false` ile kapalı. İş numaraları artık 1'den başlamaz: yenilenen pencerede, önceden iptal edilmiş bir numara yeni yüklemeyi başlamadan iptal ediyordu.
- Testler: `checks/sftp.py`'nin sunucusunun üç tür anahtarı ve izin değiştirmeyen bir klasörü, `checks/server.py`'nin okunamayan adlar gösteren ve TLS mesajı olmadan kapatan klasörleri var; pencere denemesi sağ tık menüsünü ve değişen anahtar sorusunu dener. Düzeltmeler tek tek geri alınınca testleri düşüyor (pencere denemesi bu yolla sınanmadı).
- Denendi: bütün denetimler Mac'te; SSH denetiminin tamamı ilk kez Windows 11'de (testin iki yeri Windows'a uyduruldu); gerçek pencerede RSA kaydıyla giriş, değişen anahtar ve gerçek sağ tık. Windows'ta ayarın F5'i kapattığı WebView2'den okundu, tuşa basılarak denenmedi. Linux, gerçek AWS Transfer ve Pure-FTPd denenmedi.

## 0.3.4 sürümü · 2026-12-16

- Aşağıdaki 11 düzeltme (`v0.3.4`, `ef8e113`). Windows dosyaları OpenSSL yüzünden büyüdü: program 6,3 → 10,6 MB, `-setup.exe` 2,6 → 3,7 MB, `.msi` 3,4 → 5,0 MB; ötekiler aynı. Site yenilendi (gh-pages `bd0d874`).
- Denendi: macOS (Apple Silicon) dmg'sinin içi ve penceresi (boş bir ev klasörüyle); winpc'de Windows 11: 0.3.3'ün üstüne sessiz kuruldu (tek kayıt, 0.3.4), pencere açıldı, sonra kaldırıldı; `try-deb.yml`: Ubuntu 22.04 ve 24.04. Denenmedi: Intel dmg, `.msi`, `.rpm`, AppImage.

## Hata taraması ve 11 düzeltme · 2026-12-16

- Windows: SFTP'de UTF-8 olmayan (Latin-5) bir dosya adı uygulamayı kapatıyordu. `ssh2` 0.9.7'nin `mkpath` fonksiyonu böyle bir adda panik veriyor, sürümde de `panic = "abort"` var. `vendor/ssh2` o sürümün kopyası; iki fonksiyonu değişti (`util.rs`, `session.rs`), `Cargo.toml` onu `[patch.crates-io]` ile kullanıyor. Ad artık Mac'teki gibi atlanır ve sayılır. Düzeltme `ssh2`'nin kendisine gelince kopya kalkar.
- Windows: SFTP, Windows'un kendi şifreleme kitaplığıyla (WinCNG) derleniyordu. curve25519 / ECDH olmadığı için yeni OpenSSH (10) sunucularına bağlanamıyor, anahtarlardan yalnızca parolasız eski PEM RSA ile giriyordu. `openssl-on-win32` ile OpenSSL kullanılır. Windows'ta derlemek Strawberry Perl ister.
- Windows: `comp.js`, `comb.png` gibi COM / LPT ile başlayan 4 harfli adlar aygıt adı sanılıp atlanıyordu. Artık yalnızca COM1-9 ve LPT1-9.
- Mac: "ü"yü iki parça yazan adlar (NFD) sunucuya öyle gidiyor, aynı görünen ikinci bir dosya oluşuyordu. Yüklenen ad birleşik (NFC) yazılır; sunucuda öteki yazılışı varsa o kullanılır (`server_name`). İndirme, yeniden adlandırma ve yeni klasör adı değiştirmez.
- Mac (Retina): masaüstünden bırakmanın yeri `devicePixelRatio`'ya bölünüyordu, bu yüzden sunucu paneline bırakmak bir şey yapmıyordu. wry yalnızca Windows'ta ekran pikseli verir (Linux için kodu okundu, denenmedi).
- Uygulama indirme sırasında ya da yarım bir indirmeden sonra kapanınca `.tmpXXXX` dosyası kalıyordu: Tauri süreci hemen bitirir, `NamedTempFile` silinmez. `Stop` dosyanın yolunu tutar, `RunEvent::Exit`'te siler. Yüklemede sunucudaki `ozden-….part` kalabilir (README).
- Mesajlar: SFTP sunucusu yazmayı reddedince (dolu disk) "Bağlantı kesildi" yerine nedeni söylenir ve oturum sürer; kapalı pasif FTP portu da kopan bağlantı sayılmaz.
- SFTP: parolayı soru olarak isteyen (keyboard-interactive) sunuculara girilir. Tek deneme yapılır, yanlış parola iki kez sayılmaz.
- İndirme kuyruğunun ortasında bağlantı kopunca inen dosyalar bilgisayar panelinde hemen görünür.
- Denendi: Rust testleri (Mac ve Windows 11), FTP / FTPS / SFTP denemeleri, Tauri pencere denemesi (bırakma ve kopan indirme eklendi), fmt, Clippy. Yeni sunucu denemeleri, düzeltme geri alınınca düşüyor. winpc'de uygulamanın kendi SFTP kodu: altı anahtar, parola, Latin-5 ad, OpenSSH 10.3 ile el sıkışma. Mac'te gerçek pencereye AppKit'in sürükleme olayı verildi (fare değil); pencere kapatma ve Cmd+Q ile yarım dosya kalmadı. Windows'ta pencere açılmadı; Linux denenmedi.
- Bilinen: MLSD olmayan düz FTP sunucusunda boşlukla başlayan bir ad boşluksuz okunur (suppaftp'nin LIST okuyucusu); o dosyaya erişilemez.

## 0.3.3 sürümü · 2026-12-15

- Ozden FTP adıyla ilk sürüm (`v0.3.3`, `e8821ac`): bırakma katmanı, PasswordField'in yeni göz yeri, paketlerin ana sayfası `bug7a.github.io/ozden-ftp/`. Dosyalar `Ozden.FTP_0.3.3_...`; boyutlar 0.3.2 ile aynı. Site bu dosyalara geçti (gh-pages `188eded`), JSON-LD'ye `softwareVersion` ve `downloadUrl` eklendi.
- Denendi: macOS dmg'sinin içi (`Ozden FTP.app`, 0.3.3, kimlik `io.github.bug7a.ozden-transfer`); winpc'de Windows 11: 0.3.2 (Ozden Transfer) kurulu iken 0.3.3 sessiz kuruldu, iki ayrı uygulama oldu (Başlat menüsünde ikisi, kaldırma kaydı ada göre); Ozden FTP açıldı; Ozden Transfer sessiz kaldırılınca ortak veri klasörü (`%APPDATA%\io.github.bug7a.ozden-transfer`) yerinde kaldı; sonra ikisi de kaldırıldı. `try-deb.yml`: .deb Ubuntu 22.04 ve 24.04'te kuruldu ve açıldı. Linux paket adı `ozden-ftp` (0.3.2: `ozden-transfer`), sürüm notu eskisini kaldırmayı söyler.
- winpc'de pencere açılırken ekranda biri tam ekran oyun oynuyordu; pencere 3 s açık kaldı, resmi oyunu gösterdi ve silindi. Ekranda biri varken winpc'de pencere açılmamalı: js-components'in `_ai-tools/winpc-window.sh` v2'si önde tam ekran bir program görünce hiçbir şey açmadan durur (Windows'ta henüz çalıştırılmadı: winpc kapalıydı).
- Bu Mac'e yayımlanan 0.3.3 kuruldu (`Ozden.FTP_0.3.3_aarch64.dmg`'den, yerel derlemenin yerine); açıldı.

## Ad yine Ozden FTP; bırakma katmanı · 2026-12-15

- Ad Ozden Transfer → Ozden FTP: pencere, Hakkında, uygulama adı, Cargo paketi `ozden-ftp`, README, GitHub deposu `bug7a/ozden-ftp`, site `bug7a.github.io/ozden-ftp/`, yerel klasörler `__projects/ozden-ftp` ve `webpage-ozden-ftp`. Neden: "Transfer" tek başına FTP programı olduğunu söylemiyordu; Türkçede "Özden Transfer" bir havalimanı servis firması gibi okunuyor (aramada ilk sonuçlar Antalya'daki VIP transferler ve futbol transferleri); "Ozden FTP", "Ozden DB" gibi kısa ve ne olduğu belli.
- Kimlik ve anahtarlık servisi `io.github.bug7a.ozden-transfer` kaldı: v0.3.2'yi (14 Aralık 2026, "Ozden Transfer" adıyla) kuranların kayıtlı siteleri ve parolaları bunlarla bulunur. Eski site adresine yönlendirme konmadı (kullanıcının kararı): `bug7a.github.io/ozden-transfer/` 404 verir; depo, klon ve indirme adreslerini GitHub kendisi yönlendirir.
- v0.3.2'nin indirme dosyaları `Ozden.Transfer_0.3.2_...` adında; site onlara bağlanır (`js/site.js`), bir sonraki sürüm `Ozden.FTP_...` olur. README dosyaları sonlarıyla anlatır; macOS uyarısında ad geçmez.
- Sürüklemede bırakılacak panel yarı saydam bir katmanla tamamen kaplanır, kenarlığı katmanın kendisinde: panelin mavi gölgesi tabloların ve ortadaki çizginin altında kalıp eksik görünüyordu; araç çubuğunun mavi şeridi de kalktı. Ortada "Yüklemek için buraya bırak" / "İndirmek için buraya bırak" ve hedef klasör. Masaüstünden sunucu paneline bırakmada da aynı katman. 0,15 s'de belirir, hemen kaybolur; hareket azaltma açıksa animasyon yok. Sürüklenen nesne katmanın üstünde kalır.
- Rust testleri 5/5, Tauri pencere denemesi geçti. Katman tarayıcıda fare olaylarıyla denendi (karşı panele girince açık, çıkınca ve bırakınca kapalı, aktarım başladı); Finder'dan gerçek bir sürükleme denenmedi.
- Bu Mac: `/Applications/Ozden Transfer.app` (0.3.2) Çöp Kutusu'na, yerine `Ozden FTP.app` (yerel derleme, ad-hoc imza). Aynı kimlik, aynı ayar klasörü (`~/Library/Application Support/io.github.bug7a.ozden-transfer/`, 2 kayıtlı site, 1'inin parolası anahtarlıkta). Uygulama açıldı, başlığı "Ozden FTP". İmza değiştiği için macOS, parolası kayıtlı siteye ilk bağlanışta anahtarlık izni sorar. Dock'taki sabit "Ozden Transfer" simgesi Çöp Kutusu'ndaki eski uygulamayı gösterir.

## Ad ve sürükleme nesnesi · 2026-12-14

- Ad Ozden FTP → Ozden Transfer; GitHub deposu `bug7a/ozden-transfer`, kimlik `io.github.bug7a.ozden-transfer`. Sürüm çıkmamıştı, bu Mac'te kayıtlı site yoktu: veri kaybı olmadı.
- Paneller arası sürüklemede imlecin yanında bir nesne gider: tek dosyada simgesi ve adı, birkaç dosyada "N öğe" ve arkasında ikinci bir kart. 0,18 s'de belirir; karşı panelin üstündeyken kenarı mavi olur; bırakınca imlece doğru küçülerek, başka yerde bırakınca yerinde solarak kaybolur. Hareket azaltma açıksa animasyon yok. Simgeyi tabloyla aynı fonksiyon seçer (`entryMark`).
- Boyut: Ozden DB'nin derleme ayarları (`lto`, `codegen-units = 1`, `panic = "abort"`) eklendi. Program 14,2 MB → 9,1 MB, uygulama 15 → 10 MB, DMG 5,9 MB (Ozden DB: 11 MB, 6,0 MB). 9,7 MB'lık programın 3,1 MB'ı SFTP'nin OpenSSL'i, 0,1 MB'ı libssh2, 0,25 MB'ı rustls'in ring parçası (bağlayıcı haritası ile ölçüldü). Simge (810 KB) kayıpsız sıkıştırmayla küçülmüyor: ağırlığı resmin dokusundan; 256 renk görünür benek bıraktığı için yapılmadı.

## Claude hata raporu düzeltmeleri · 2026-12-14

- Claude hata raporundaki 13 hata (rapor 14 Aralık 2026'da silindi) düzeltildi. FTPS oturum sürdürme, izin koruma, sembolik bağlantı, kota, "total" satırı ve indirme izni için denemeler eklendi; deneme sunucusu artık oturum sürdürmeyi şart koşar ve MLSD'de izinleri gösterir. exFAT denemesi `exfat_download` (isteğe bağlı, disk görüntüsüyle) geçti.
- İki klasör derindeki 10 küçük dosya (komut başına 40 ms gecikme): 18,8 s → 8,9 s, komut 449 → 219.
- Rust testleri, FTP / FTPS / SFTP denemeleri, Tauri pencere denemesi, fmt ve Clippy geçti. Gerçek vsftpd ile denenmedi (Homebrew paketi TLS desteksiz). Windows ve Linux denenmedi.

## 0.3.1 düzeltmeleri · 2026-12-13

- Hata raporundaki beş sorunu (rapor 14 Aralık 2026'da silindi) giderdik. Dosya zamanını doğrulama, yarım indirmenin tamamını karşılaştırma, SFTP üzerinde hedefi koruyarak değiştirme, indirmeyi iptal etme ve doğru kuyruk sonucunu gösterme için testler eklendi.
- Yerel FTP, FTPS ve SFTP testleri, Tauri pencere denemesi, Rust testleri, Clippy ve JavaScript sözdizimi denetimleri geçti. Genel erişime açık sunucu ile Windows ve Linux denemeleri bekliyor.
- macOS arm64 paketi oluşturuldu ve bu bilgisayara kuruldu. Uygulama açıldı. Yerel imza, logo ve tek Dock kaydı doğrulandı. Apple dağıtım onayı alınmadı.
