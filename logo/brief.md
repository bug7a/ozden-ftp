# Ozden Transfer uygulama simgesi

13 Aralık 2026 · [Özgün PNG](ozden-transfer.png) · 1254 × 1254 · RGBA

Ozden DB ile Dock'ta aynı aileden görünecek sade bir simge. Koyu grafit zemin üzerinde beyaz bir klasör, yüklemeyi ve indirmeyi anlatan iki ok. Sağ ok altın sarısı, sol ok beyaz. 32 pikselde de iki yön ayırt edilebilmeli. Metin, rozet ve ek süsleme yok.

Görsel OpenAI görüntü modeliyle üretildi. Özgün dosyada köşelerin dışı saydamdır. Tauri'nin masaüstü simgelerini proje kökünden yeniden üretmek için aşağıdaki komutlar kullanılır.

```sh
cargo tauri icon logo/ozden-transfer.png -o .checks/ftp-logo
cp .checks/ftp-logo/{icon.icns,icon.ico,32x32.png,128x128.png,128x128@2x.png} src-tauri/icons/
```
