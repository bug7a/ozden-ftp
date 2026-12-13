# Ozden FTP 0.3.0 hata raporu

13 Aralık 2026 · macOS arm64 · İncelenen sürüm `b9e7b8f`

**Karar önerisi** — İlk iki hata dosya içeriğini kaybettirebildiği için düzeltilmeden sürüm dağıtılmamalı. Diğer üç hata temel aktarım işlemlerini veya sonuç bildirimini etkiliyor. Beş bulgu da yeniden üretildi. Hiçbir düzeltme uygulanmadı.

## Şimdilik nasıl kullanmalı?

- FTP veya FTPS kullanırken **Yalnızca kaynak daha yeniyse kopyala** seçeneği yerine **Farklı kaydet** ile ayrı bir kopya oluştur. İki dosyayı kontrol etmeden birinin üzerine yazma.
- Bağlantı koptuysa kuyruğu temizleyip indirmeyi baştan başlat. Kuyruğu temizlemek yarım kopyayı ve bekleyen işlerin listesini kaldırır. Önce bekleyenleri not et.
- SFTP üzerinde aynı ada yükleme reddedilirse mevcut dosyayı silme. Yeni adla yükle.
- İptalden sonra bağlantı hatası görürsen tekrar bağlan ve hedef klasörü kontrol et. Sonuç için kuyruktaki dosya satırlarına bak.

## 1. Kritik · Eski dosya daha yeni sunucu dosyasının üzerine yazılıyor

**Koşul.** Sunucu ayrıntılı `MLSD` listelemesini desteklemiyor. Uygulama `LIST` çıktısına geçiyor. Bu çıktı değişiklik saatini yalnızca dakika hassasiyetiyle veriyor.

**Deneme.** Aynı dakikada yerel `timeline.txt` dosyasının zamanını 10. saniyeye, sunucudakini 55. saniyeye ayarla. İçeriklerini farklı tut. Yükleme sırasında yalnızca daha yeni kaynağı kopyalama seçeneğini kullan.

**Gözlem.** Yerel dosya 45 saniye daha eskiydi. Sunucunun gerçek zamanı 1797171775, listeden okunan zaman 1797171720 ve yerel zaman 1797171730 idi. Uygulama sunucudaki `newer remote` içeriğini `older local` ile değiştirdi. Saniye bilgisi veren FTPS kontrolünde aynı işlem doğru biçimde atlandı. Farkı oluşturan etken listeleme biçimi.

**Neden.** [files.rs, 236–276](src-tauri/src/files.rs#L236) listeyi okurken zaman hassasiyetini kaybediyor. [batch.rs, 265–291](src-tauri/src/batch.rs#L265) sıfırdan farklı tüm tarihleri kesin kabul ediyor. Dosyaya özel tarih sorgusu yükleme kararında kullanılmıyor.

**Düzeltme ölçütü.** Karşılaştırmadan önce sunucudan güvenilir değişiklik zamanı alınmalı. Zaman kesin olarak karşılaştırılamıyorsa otomatik üzerine yazma durmalı. Test aynı dakika içinde daha eski, eşit ve daha yeni kaynakları iki yönde de kapsamalı. Toplu uygulama seçeneği de denenmeli.

## 2. Kritik · Yarım indirmede iki farklı sürüm tek dosyada birleşebiliyor

**Koşul.** Kesintiden sonra uzak içerik değişiyor ancak dosyanın yolu, boyutu, değişiklik zamanı ve kesintiden önceki son 64 KiB aynı kalıyor.

**Deneme.** 600.001 baytlık örneğin 200.000 baytını eski sürümden indirilmiş olarak hazırla. Eski sürümün ilk baytı 255, sunucudaki yeni dosyanın ilk baytı 0 olsun. Geri kalanı ve dosya bilgilerini aynı tut. İndirmeye devam et ve son dosyayı kaynakla bayt bayt karşılaştır.

**Gözlem.** FTP, FTPS ve SFTP sunucularının üçünde de uygulama başarı bildirdi. Yerel dosya doğru uzunluktaydı ancak ilk baytı 255 kaldı. Kaynakla eşleşmeyen içerik son dosya adıyla kaydedildi.

**Neden.** [download.rs, 43–107](src-tauri/src/download.rs#L43) yerel geçici kopyanın SHA-256 özetini kaydedilmiş yerel özetle karşılaştırıyor. Sunucu ile yalnızca son 65.536 bayt karşılaştırılıyor. Bu denemede ilk 134.464 bayttaki değişiklikler bu kontrolün dışındaydı.

**Düzeltme ölçütü.** Tamamlanan dosyayı yayımlamadan önce güvenilir bir kaynak özetiyle doğrula veya önceden alınan bölümün tamamını kaynakla karşılaştır. Doğrulama yapılamıyorsa güvenli varsayılan baştan indirme olsun. Farklı sürümler birleşmemeli ve mevcut hedef hata halinde korunmalı. İlk bayt, örtüşen alan ve aynı kalan kaynak için ayrı testler gerekli.

## 3. Yüksek · SFTP’de onaylanan üzerine yazma başarısız oluyor

**Deneme.** AsyncSSH 2.24.2 üzerinde klasör oluştur, dosyayı yükle. Yerel içeriği değiştirip aynı hedefe bu kez **Üzerine yaz** seçeneğiyle yükle.

**Gözlem.** İlk yükleme başarılı oldu. İkinci yüklemede genel bir sunucu reddi mesajı gösterildi. İlk içerik sunucuda kaldı. Bu sorun denenen sunucuda geçerli, tüm SFTP sunucuları için doğrulanmadı.

**Neden.** [sftp.rs, 179–213](src-tauri/src/sftp.rs#L179) geçici dosyayı hedef ada geçirirken `RenameFlags::OVERWRITE` kullanıyor. Denenen sunucunun standart yeniden adlandırma işlemi var olan hedefi değiştirmiyor. Projedeki [üzerine yazma testi](src-tauri/src/checks.rs#L312) yalnızca FTP ailesinde çalışıyor.

**Düzeltme ölçütü.** Uyumlu sunucuda desteklenen değiştirme işlemi kullanılmalı. Dosyayı kaybetmeden değiştirme olanağı yoksa kullanıcıya nedeni ve farklı adla kaydetme seçeneği gösterilmeli. Eski hedef önceden silinmemeli. Deneme sonunda hedef içeriği ve geçici dosyalar sunucuda kontrol edilmeli.

## 4. Yüksek · İndirmeyi son anda iptal etmek oturumu düşürüyor

**Deneme.** FTP ve FTPS üzerinden bir alt klasörden 600.001 bayt indir. Rust testinde son ilerleme bildirimi geldiği anda, dosya son adına taşınmadan iptal iste. Ardından açık klasörü tekrar listele.

**Gözlem.** Her iki bağlantıda sunucu veri kanalını kapatmıştı. İptal isteği sonrasında uygulama bağlantının koptuğunu bildirdi ve sonraki klasör işlemi başarısız oldu. SFTP kontrolünde sonuç iptaldi ve kök klasör okunabildi.

**Neden.** [batch.rs, 125–130](src-tauri/src/batch.rs#L125) son bildirimin ardından iptali denetliyor. [files.rs, 446–452](src-tauri/src/files.rs#L446) veri akışı bitmiş olsa da iptal komutu gönderiyor ve sonucunu yok sayıyor. [Klasöre dönüş](src-tauri/src/batch.rs#L308) hatası asıl iptal sonucunu bağlantı hatasına dönüştürüyor.

**Düzeltme ölçütü.** Akışın ortasındaki iptal ve veri bittikten sonraki iptal ayrı ele alınmalı. Sunucunun tamamlanma ve iptal yanıtları doğru tüketilmeli. Her iki durumda da hedef korunmalı, kuyruk iptal göstermeli ve sağlıklı oturumda bir sonraki listeleme ile aktarım çalışmalı.

## 5. Yüksek · Başarısız aktarımdan sonra durum çubuğu başarı bildiriyor

**Deneme.** Türkçe arayüzde tek dosyalık yüklemeyi reddeden, ardından hedef klasörü yenilerken bağlantı hatası döndüren iki yanıtı tarayıcı testinde sırayla ver.

**Gözlem.** Kuyrukta 0/1 ve 1 başarısız, bağlantı alanında Bağlantı yok görünürken alt satırda “İşlem tamamlandı. Klasörü yenile.” yazdı. Hiçbir dosya başarıyla aktarılmadı.

**Neden.** [app.js, 171–180](ui/app.js#L171) yenileme başarısız olunca önceki yazmayı başarılı varsayıyor. [queue.js, 251–262](ui/queue.js#L251) bu mesajı, kuyruk hataları ile iptal durumunu değerlendirmeden döndürüyor.

**Düzeltme ölçütü.** Öncelikle gerçek aktarım sonucu bildirilmeli. Listeleme hatası ayrıca gösterilmeli. Tam başarısızlık, kısmi başarı, iptal ve tüm dosyalar başarıyla aktarıldıktan sonra yenileme hatası ayrı ayrı sınanmalı.

## İnceleme kapsamı

- Uygulama koduyla aynı Rust dosyalarını kullanan yalıtılmış proje kopyasında test senaryoları genişletildi. Üretim kodunda değişiklik yapılmadı. Denemelerde proje testlerindeki geçici klasörler ve yalnızca bu bilgisayardan erişilen sunucular kullanıldı.
- FTP ve FTPS için pyftpdlib 2.2.0, SFTP için AsyncSSH 2.24.2 kullanıldı. İkinci denemede yarım dosya hazırlanıp kalan bölüm gerçek yerel bağlantı üzerinden alındı. Dördüncü denemede iptal zamanı test tarafından belirlendi. Beşinci deneme Chrome üzerinden kontrollü yanıtlarla yapıldı.
- Bu rapor dosya aktarımı ve arayüz sonuçlarına odaklanır. Genel erişime açık sunucular, fiziksel ağ kesintisi, Windows ve Linux denenmedi.
- Önerilen sıra önce 1 ve 2, ardından 3, 4 ve 5. Düzeltmeler, yeni sürümün paketlenmesi ve kurulu uygulamanın değiştirilmesi kullanıcı onayını bekliyor.
