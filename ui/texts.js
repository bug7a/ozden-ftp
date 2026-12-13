/* Bismillah */

/*
texts.js — Ozden FTP v0.1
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
    "Done. Refresh the folder.": "İşlem tamamlandı. Klasörü yenile.",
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
