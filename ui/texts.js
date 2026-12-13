/* Bismillah */

/*
texts.js — Ozden FTP v0.3.1
Interface labels and messages from the file service.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

const language = new URLSearchParams(location.search).get("lang") || navigator.language;
const isTurkish = language.toLowerCase().startsWith("tr");
const translations = {
    "selected": "seçili",
    "Waiting": "Bekliyor",
    "Transferring": "Aktarılıyor",
    "Direction": "Yön",
    "Status": "Durum",
    "Retry": "Yeniden dene",
    "Show or hide transfers": "Aktarımları göster veya gizle",
    "Clear transfers": "Aktarımları temizle",
    "Remaining": "Kalan",
    "/s": "/sn",
    "failed": "başarısız",
    "File exists": "Aynı adlı dosya var",
    "Source": "Kaynak",
    "Destination": "Hedef",
    "Action": "İşlem",
    "Skip": "Atla",
    "Skipped": "Atlandı",
    "Save as": "Farklı kaydet",
    "Only if newer": "Yalnızca kaynak daha yeniyse kopyala",
    "Apply to remaining conflicts": "Kalan çakışmalara da uygula",
    "Cancel queue": "Kuyruğu iptal et",
    "Continue": "Devam et",
    "Discard unfinished transfers?": "Yarım kalan aktarımlar kaldırılsın mı?",
    "The new queue replaces the old one.": "Yeni kuyruk öncekinin yerini alacak.",
    "Cancel after this file": "Bu dosyadan sonra iptal edilecek",
    "Reconnect to the same server to retry.": "Yeniden denemek için aynı sunucuya bağlan.",
    "Return to the original folders?": "Aktarımın başladığı klasörlere dönülsün mü?",
    "Partial downloads will be removed.": "Yarım kalan geçici indirmeler silinecek.",
    "Drop on the other pane": "Karşı panele bırak",
    "Desktop drop is unavailable.": "Masaüstünden sürükle bırak kullanılamıyor.",
    "Upload dropped items?": "Bırakılan öğeler yüklensin mi?",
    "This server could not replace the file safely. Retry with Save as.": "Sunucu dosyayı güvenle değiştiremedi. Farklı kaydet ile yeniden dene.",
    "Cannot compare modification dates.": "Değişiklik tarihleri karşılaştırılamadı.",
    "Folder tree is too deep.": "Klasör iç içe geçme sınırını aşıyor.",
    "Source changed. Retry from the beginning.": "Kaynak değişti. Baştan yeniden dene.",
    "Quick connect": "Hızlı bağlantı",
    "Sites": "Siteler",
    "Save site": "Siteyi kaydet",
    "Update site": "Siteyi güncelle",
    "Site saved": "Site kaydedildi",
    "Delete site": "Siteyi sil",
    "Delete site?": "Site ve kayıtlı bilgileri silinsin mi?",
    "Private key": "Özel anahtar",
    "Remove key": "Anahtarı kaldır",
    "Passphrase": "Anahtar parolası",
    "Saved in keyring": "Anahtarlıkta kayıtlı",
    "Site name": "Site adı",
    "Store password in the system keyring": "Parolayı sistem anahtarlığında sakla",
    "Bookmarks": "Yer imleri",
    "Bookmark both folders": "İki klasörü yer imlerine ekle",
    "Delete bookmark": "Yer imini sil",
    "Delete bookmark?": "Yer imi silinsin mi?",
    "Verify server key": "Sunucu anahtarını doğrula",
    "Trust and connect": "Güven ve bağlan",
    "Compare this fingerprint with the one supplied by the server administrator.": "Bu parmak izini sunucu yöneticisinden aldığın değerle karşılaştır.",
    "Connected. Previous folders could not be restored.": "Bağlandı. Önceki klasörler açılamadı.",
    "Cannot read or save the site list.": "Site listesi okunamadı veya kaydedilemedi.",
    "The system keyring is unavailable. Check access or enter a password.": "Sistem anahtarlığına erişilemiyor. İzinleri kontrol et veya parolanı gir.",
    "Site not found.": "Site bulunamadı.",
    "Choose a unique name.": "Kullanılmayan bir ad seç.",
    "The server key changed. Connection blocked.": "Sunucu anahtarı değişti. Bağlantı engellendi.",
    "Enter a password to save it.": "Önce bağlantı çubuğuna parolayı gir.",
    "Changing this connection clears its bookmarks and saved password.": "Bağlantı bilgileri değiştiğinde yer imleri ve kayıtlı parola silinir.",
    "Site saved, but the old keyring entry could not be removed.": "Site kaydedildi ancak eski anahtarlık kaydı silinemedi.",
    "Cannot open the saved folders.": "Kayıtlı klasörler açılamadı.",
    "SSH handshake failed. Check the host and port.": "SSH bağlantısı kurulamadı. Sunucuyu ve portu kontrol et.",
    "No server fingerprint.": "Sunucunun parmak izi alınamadı.",
    "Check the private key, passphrase and username.": "Özel anahtarı, anahtar parolasını ve kullanıcı adını kontrol et.",
    "The server did not start SFTP.": "Sunucu SFTP oturumunu başlatamadı.",
    "Protocol": "Protokol",
    "Host": "Sunucu",
    "Port": "Port",
    "Username": "Kullanıcı adı",
    "Password": "Parola",
    "Show password": "Parolayı göster",
    "Hide password": "Parolayı gizle",
    "Connect": "Bağlan",
    "Disconnect": "Bağlantıyı kes",
    "Connected": "Bağlandı",
    "Not connected": "Bağlantı yok",
    "Connecting…": "Bağlanıyor…",
    "Disconnecting…": "Bağlantı kesiliyor…",
    "Computer": "Bilgisayar",
    "Server": "Sunucu",
    "Up one folder": "Üst klasör",
    "Choose folder": "Klasör seç",
    "Refresh": "Yenile",
    "Filter": "Filtrele",
    "New folder": "Yeni klasör",
    "More actions": "Diğer işlemler",
    "Rename": "Yeniden adlandır",
    "Delete": "Sil",
    "Delete permanently?": "Kalıcı olarak silinsin mi?",
    "Save": "Kaydet",
    "Cancel": "Vazgeç",
    "Replace file?": "Dosyanın üzerine yazılsın mı?",
    "Replace": "Üzerine yaz",
    "Upload": "Yükle",
    "Download": "İndir",
    "Uploaded": "Yüklendi",
    "Downloaded": "İndirildi",
    "Transfers": "Aktarımlar",
    "Name": "Ad",
    "Size": "Boyut",
    "Modified": "Değişiklik tarihi",
    "Folder is empty": "Klasör boş",
    "No matches": "Eşleşme yok",
    "items": "öğe",
    "skipped": "atlanmış",
    "Ready": "Hazır",
    "Working…": "İşleniyor…",
    "Done": "Tamamlandı",
    "Failed": "Başarısız",
    "Canceled": "İptal edildi",
    "Connect to a server": "Sunucuya bağlan",
    "Enter the connection details above.": "Yukarıdaki bağlantı bilgilerini doldur.",
    "Use plain FTP?": "Şifresiz FTP kullanılsın mı?",
    "FTP sends your password and files without encryption.": "FTP, parolanı ve dosyalarını şifrelemeden gönderir.",
    "Plain FTP": "Şifresiz FTP",
    "Explicit TLS": "Açık TLS",
    "Open the desktop app to manage files.": "Dosyaları yönetmek için masaüstü uygulamasını aç.",
    "Connection lost. Reconnect to the server.": "Bağlantı kesildi. Sunucuya yeniden bağlan.",
    "Check the local path, permissions and available space.": "Yerel yolu, izinleri ve boş disk alanını kontrol et.",
    "Server refused the operation. Check permissions and the file name.": "Sunucu işlemi reddetti. İzinleri ve dosya adını kontrol et.",
    "Choose a valid file name.": "Geçerli bir dosya adı gir.",
    "An item with that name already exists.": "Bu adla bir öğe zaten var.",
    "TLS failed. Check the certificate and explicit FTPS support.": "TLS bağlantısı kurulamadı. Sertifikayı ve açık FTPS desteğini kontrol et.",
    "Data connection failed. Check passive FTP support.": "Veri bağlantısı kurulamadı. Pasif FTP desteğini kontrol et.",
    "Check the host, port and username.": "Sunucu adresini, portu ve kullanıcı adını kontrol et.",
    "Cannot reach the server. Check the host and port.": "Sunucuya ulaşılamadı. Adresi ve portu kontrol et.",
    "Login failed. Check the username and password.": "Oturum açılamadı. Kullanıcı adını ve parolayı kontrol et.",
    "The folder is not empty.": "Klasör boş değil.",
    "Cannot verify the destination. The listing is incomplete.": "Hedef doğrulanamadı. Klasörün tamamı okunamadı.",
    "File size changed during transfer.": "Aktarım sırasında dosya boyutu değişti.",
    "Another operation is running.": "Başka bir işlem devam ediyor.",
    "Operation failed.": "İşlem başarısız oldu.",
    "Could not refresh the folder.": "Klasör yenilenemedi.",
};

function tx(key) {
    return isTurkish && Object.hasOwn(translations, key) ? translations[key] : key;
}

const locale = isTurkish ? "tr-TR" : "en-GB";
const dateFormat = new Intl.DateTimeFormat(locale, {
    day: "2-digit", month: "short", year: "numeric", hour: "2-digit", minute: "2-digit",
});

function fileSize(bytes) {
    const units = ["B", "KB", "MB", "GB", "TB"];
    let index = 0;
    while (bytes >= 1024 && index < units.length - 1) {
        bytes /= 1024;
        index++;
    }
    return bytes.toLocaleString(locale, { maximumFractionDigits: 1 }) + " " + units[index];
}
