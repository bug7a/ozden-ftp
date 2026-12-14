/* Bismillah */

/*

texts.js - the website of Ozden Transfer v0.1

THE TEXTS OF THE SITE, in English (the default) and Turkish (?lang=tr). The English text is the source: a change
there is carried over to Turkish at the same time. The app speaks both languages too: the names of its buttons in
these texts are the names of ui/texts.js of the app (Upload: Yükle, Retry: Yeniden dene...). The numbers (the version,
the sizes of the files) are in SITE_CONFIG (site.js), not here. The keys of nav are the keys of the sections too
(SITE_CONFIG.navSections).

Started Date: December 2026
Webpage: https://bug7a.github.io/ozden-transfer/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0

*/

"use strict";

const SITE_TEXTS = {

    en: {
        pageTitle: "Ozden Transfer – a small, free FTP, FTPS and SFTP client",
        metaDescription: "A small, free, open-source FTP, FTPS and SFTP client for macOS, Windows and Linux: two folders side by side, whole folders in a queue, safe defaults. Try it in your browser.",
        nav: { features: "Features", files: "Your files", download: "Download", source: "GitHub", sourceHint: "The source code on GitHub", language: "Türkçe", languageHint: "Bu sayfa Türkçe", menu: "Sections" },

        hero: {
            title: "Your files and your server, side by side",
            text: "A small, free FTP, FTPS and SFTP client for macOS, Windows and Linux, with defaults that keep your files safe.",
            downloadFor: "Download for {system}",
            download: "Download",
            demo: "See the live demo",
            source: "Source code",
            meta: "Version {version} · Free and open source (Apache 2.0) · No account, no tracking",
            metaBefore: "The first release is being prepared · Free and open source (Apache 2.0) · No account, no tracking",
        },

        why: {
            label: "Why Ozden Transfer",
            items: [
                { icon: "download", title: "A few MB", text: "The window is the web view of your system, the work is done in Rust. No browser is packed into it." },
                { icon: "done", title: "Never half a file", text: "A copy is written under a temporary name and takes its own name only when it is whole." },
                { icon: "lock", title: "Encrypted by default", text: "FTPS is the first choice, SFTP is one click away. Plain FTP works too, after it asks you." },
                { icon: "alert", title: "Asked first", text: "A file with the same name, an unknown SSH server, a delete: each waits for your answer." },
            ],
        },

        demo: {
            label: "Live demo",
            note: "The real window of the app, running in your browser with a sample computer and a sample server. Nothing is read from your computer and nothing is sent anywhere.",
            click: "Click to try it",
            open: "Open in a window of its own",
            narrow: "On a narrow screen this is only a picture: the window needs a wider one.",
            scenes: "What the demo shows",
            sceneNames: { folders: "Folders", queue: "Queue", conflict: "Same name", server: "New server" },
        },

        features: {
            title: "What it does",
            intro: "The everyday work of putting a website on its server and bringing files back, in one window that follows the light or dark look and the language of your system (English or Turkish).",
            items: [
                { icon: "server", title: "Connections", text: "FTPS, SFTP or plain FTP: a host, a port, a user name and a password. The certificate of an FTPS server is checked, and the connection stops when it can not be trusted." },
                { icon: "key", title: "SSH keys", text: "Sign in to an SFTP server with a password or with your private key file. The passphrase of the key is used once and never stored." },
                { icon: "history", title: "Saved sites", text: "Give a connection a name: next time it opens with both folders where you left them. Its password is kept only if you want, in the store of your system (Keychain, Credential Manager, Secret Service), never in a file." },
                { icon: "swap", title: "Drag and drop", text: "Drag rows from one side to the other, or drop files and folders from your desktop onto the server. It is always a copy: the source stays where it is." },
                { icon: "folder", title: "Whole folders", text: "Select as many files and folders as you like. A folder goes with everything in it, its empty folders too, and joins the folder of the same name if there is one." },
                { icon: "queue", title: "A queue you can watch", text: "Files go one after another, each with its size, its speed and the time left. Cancel stops the queue, Retry takes up the files that failed or are still waiting." },
                { icon: "copy", title: "The same name", text: "Skip the file, save it under another name, replace the old one, or copy it only if it is newer. One answer can hold for the rest of the queue." },
                { icon: "star", title: "Folder pairs", text: "Bookmark two folders that belong together, one here and one on the server, and open both with a single choice." },
                { icon: "edit", title: "Folders in order", text: "Make a folder, rename, delete, and filter the names as you type, on both sides. Every row shows its size and its date." },
            ],
        },

        files: {
            title: "Your files come first",
            intro: "A transfer that goes wrong must not cost you the file that was there. These are the rules the app keeps.",
            items: [
                { title: "Whole, or not at all", text: "A file is written next to its target under a temporary name. When the transfer fails or you cancel it, the old file is still there, unchanged." },
                { title: "Skip is the first answer", text: "A file is never replaced on its own. The window shows the dates of both files, and the choice it starts with is Skip." },
                { title: "Newer means newer", text: "When a server can not tell the exact time of a file, \"Only if newer\" stops and says so. It does not guess." },
                { title: "No mixed versions", text: "After a cut connection, Retry compares the part you have with the server, byte by byte. A file that changed in the meantime is never joined to its old half." },
                { title: "Servers you know", text: "A new SSH server shows its fingerprint and waits for your yes. If its key changes later, the connection is refused before your password is sent." },
                { title: "A careful delete", text: "A delete asks first and shows the folder and the name. It takes a file or an empty folder, never a full one." },
            ],
            note: "The files of a live website are precious all the same: keep a backup before you replace them. If the connection is lost during an upload, a file named ozden-….part may stay on the server; you can delete it. The app is given as it is, without a warranty (Apache License 2.0).",
        },

        download: {
            title: "Download",
            intro: "Free, for macOS, Windows and Linux. Version {version}.",
            introBefore: "The first release is being prepared. It will be free, for macOS, Windows and Linux.",
            textBefore: "So far the app has been tried on a Mac with Apple Silicon, with FTP, FTPS and SFTP test servers. The files for Windows and Linux come here after they are tried there too.",
            demo: "See the live demo",
            follow: "Follow it on GitHub",
            systems: { mac: "macOS", windows: "Windows", linux: "Linux" },
            files: {
                macArm: "Apple Silicon",
                macIntel: "Intel",
                windowsSetup: "Installer",
                windowsMsi: "Windows Installer package",
                linuxDeb: "Debian package",
                linuxRpm: "RPM package",
                linuxAppImage: "AppImage",
            },
            notes: {
                mac: "The app is not signed with a certificate yet, so macOS asks once: when it says \"Ozden Transfer can't be opened\", open System Settings → Privacy & Security and press Open Anyway.",
                windows: "The setup files are not signed with a certificate yet: when SmartScreen says \"Windows protected your PC\", press More info, then Run anyway.",
                linux: "The AppImage carries its own WebKitGTK, so it is larger; give it the right to run: chmod +x Ozden*.AppImage",
            },
            allVersions: "All the versions and their notes, on GitHub",
            sourceTitle: "Or build it from the source",
            sourceText: "With Rust 1.90 or newer, a C compiler, Perl and the Tauri CLI:",
            sourceComment: "# the installer of this system, in target/release/bundle/",
            copy: "Copy the commands",
            copied: "Copied",
        },

        made: {
            title: "Made with",
            intro: "The window of Ozden Transfer is a page written with basic.js and the OzdenUI components in their minimal look. This site is made of the same files.",
            items: [
                { name: "basic.js", text: "The whole window in plain JavaScript: no markup, no CSS to write, no build step." },
                { name: "OzdenUI", text: "The components: the two file tables, the queue, the fields, the dialogs, the menus." },
                { name: "OzdenUI for Tauri", text: "The template of a desktop app like this one. Start your own app from it." },
                { name: "OzdenUI skill", text: "Teaches your AI coding tool (Claude Code, Codex, Cursor...) to build interfaces with OzdenUI." },
                { name: "Tauri and Rust", text: "The desktop app, and the work with the files and the server." },
            ],
        },

        footer: {
            author: "Made by Buğra Özden",
            appAI: "The app: with the help of Codex (OpenAI)",
            siteAI: "This page: with the help of Claude Code (Anthropic)",
            license: "Apache License 2.0",
            source: "Source code",
            sister: "Ozden DB, the database editor of the same family",
        },
    },

    tr: {
        pageTitle: "Ozden Transfer – küçük, ücretsiz FTP, FTPS ve SFTP istemcisi",
        metaDescription: "macOS, Windows ve Linux için küçük, ücretsiz, açık kaynak FTP, FTPS ve SFTP istemcisi: yan yana iki klasör, sıraya giren bütün klasörler, güvenli varsayılanlar. Tarayıcıda deneyin.",
        nav: { features: "Özellikler", files: "Dosyalarınız", download: "İndir", source: "GitHub", sourceHint: "GitHub'da kaynak kod", language: "English", languageHint: "This page in English", menu: "Bölümler" },

        hero: {
            title: "Dosyalarınız ve sunucunuz yan yana",
            text: "macOS, Windows ve Linux için küçük, ücretsiz bir FTP, FTPS ve SFTP istemcisi. Varsayılan ayarları dosyalarınızı korur.",
            downloadFor: "{system} için indir",
            download: "İndir",
            demo: "Canlı demoyu görün",
            source: "Kaynak kod",
            meta: "Sürüm {version} · Ücretsiz ve açık kaynak (Apache 2.0) · Hesap yok, izleme yok",
            metaBefore: "İlk sürüm hazırlanıyor · Ücretsiz ve açık kaynak (Apache 2.0) · Hesap yok, izleme yok",
        },

        why: {
            label: "Neden Ozden Transfer",
            items: [
                { icon: "download", title: "Birkaç MB", text: "Pencere, sisteminizin web görünümüdür; işi Rust yapar. İçine ayrıca bir tarayıcı konmadı." },
                { icon: "done", title: "Yarım dosya yok", text: "Kopya geçici bir adla yazılır, kendi adını ancak tamamlanınca alır." },
                { icon: "lock", title: "Varsayılan: şifreli", text: "İlk seçenek FTPS'tir, SFTP bir tık uzakta. Düz FTP de çalışır, ama önce size sorar." },
                { icon: "alert", title: "Önce sorulur", text: "Aynı adlı bir dosya, tanınmayan bir SSH sunucusu, bir silme: hepsi yanıtınızı bekler." },
            ],
        },

        demo: {
            label: "Canlı demo",
            note: "Uygulamanın gerçek penceresi, tarayıcınızda örnek bir bilgisayar ve örnek bir sunucuyla çalışıyor. Bilgisayarınızdan hiçbir şey okunmaz, hiçbir yere bir şey gönderilmez.",
            click: "Denemek için tıklayın",
            open: "Kendi penceresinde açın",
            narrow: "Dar bir ekranda bu yalnızca bir resim: pencere daha geniş bir ekran ister.",
            scenes: "Demonun gösterdiği",
            sceneNames: { folders: "Klasörler", queue: "Kuyruk", conflict: "Aynı ad", server: "Yeni sunucu" },
        },

        features: {
            title: "Neler yapar",
            intro: "Bir web sitesini sunucusuna koymak ve dosyaları geri almak için günlük iş, tek pencerede. Pencere sisteminizin açık ya da koyu görünümüne ve diline uyar (Türkçe ya da İngilizce).",
            items: [
                { icon: "server", title: "Bağlantılar", text: "FTPS, SFTP ya da düz FTP: sunucu, port, kullanıcı adı ve parola. FTPS sunucusunun sertifikası denetlenir, güvenilmezse bağlantı durur." },
                { icon: "key", title: "SSH anahtarları", text: "SFTP sunucusuna parolayla ya da özel anahtar dosyanızla girin. Anahtarın parolası bir kez kullanılır, hiç saklanmaz." },
                { icon: "history", title: "Kayıtlı siteler", text: "Bağlantıya bir ad verin: bir dahaki sefere iki klasör de bıraktığınız yerde açılır. Parolası yalnızca isterseniz saklanır; bir dosyada değil, sisteminizin deposunda (Anahtar Zinciri, Kimlik Bilgileri Yöneticisi, Secret Service)." },
                { icon: "swap", title: "Sürükle bırak", text: "Satırları bir taraftan ötekine sürükleyin ya da masaüstünüzden dosya ve klasörleri sunucunun üstüne bırakın. Bu her zaman bir kopyadır: kaynak yerinde kalır." },
                { icon: "folder", title: "Bütün klasörler", text: "İstediğiniz kadar dosya ve klasör seçin. Klasör, boş alt klasörleri dahil içindeki her şeyle gider; aynı adlı bir klasör varsa onunla birleşir." },
                { icon: "queue", title: "İzlenen bir kuyruk", text: "Dosyalar sırayla gider; boyutu, hızı ve kalan süresi görünür. Vazgeç kuyruğu durdurur, Yeniden dene başarısız olan ve bekleyen dosyaları işler." },
                { icon: "copy", title: "Aynı ad", text: "Dosyayı atlayın, başka adla kaydedin, eskisinin üzerine yazın ya da yalnızca daha yeniyse kopyalayın. Tek bir yanıt kuyruğun kalanı için de geçerli olabilir." },
                { icon: "star", title: "Klasör çiftleri", text: "Birlikte çalıştığınız iki klasörü, buradakini ve sunucudakini, yer imlerine ekleyin; tek seçimle ikisini birden açın." },
                { icon: "edit", title: "Düzenli klasörler", text: "İki tarafta da klasör oluşturun, yeniden adlandırın, silin; adları yazarken filtreleyin. Her satırda boyut ve tarih görünür." },
            ],
        },

        files: {
            title: "Önce dosyalarınız",
            intro: "Ters giden bir aktarım, yerindeki dosyayı kaybettirmemeli. Uygulamanın uyduğu kurallar bunlar.",
            items: [
                { title: "Ya tam ya hiç", text: "Dosya, hedefinin yanına geçici bir adla yazılır. Aktarım başarısız olursa ya da vazgeçerseniz eski dosya değişmeden yerinde durur." },
                { title: "İlk yanıt: Atla", text: "Hiçbir dosyanın üzerine kendiliğinden yazılmaz. Pencere iki dosyanın da tarihini gösterir, seçili gelen yanıt Atla'dır." },
                { title: "Yeni, gerçekten yeni", text: "Sunucu bir dosyanın kesin zamanını söyleyemiyorsa \"Yalnızca kaynak daha yeniyse kopyala\" durur ve bunu bildirir. Tahmin etmez." },
                { title: "Karışmış sürüm yok", text: "Bağlantı koptuktan sonra Yeniden dene, elinizdeki parçayı sunucudakiyle bayt bayt karşılaştırır. Bu arada değişen bir dosya, eski yarısıyla asla birleştirilmez." },
                { title: "Tanıdığınız sunucular", text: "Yeni bir SSH sunucusu parmak izini gösterir ve onayınızı bekler. Anahtarı sonradan değişirse bağlantı, parolanız gönderilmeden reddedilir." },
                { title: "Dikkatli silme", text: "Silmeden önce sorulur; klasör ve ad gösterilir. Yalnızca bir dosya ya da boş bir klasör silinir, dolu bir klasör asla." },
            ],
            note: "Yine de canlı bir sitenin dosyaları değerlidir: üzerlerine yazmadan önce yedeğini alın. Yükleme sırasında bağlantı koparsa sunucuda ozden-….part adlı bir dosya kalabilir; onu silebilirsiniz. Uygulama olduğu gibi, garantisiz verilir (Apache Lisansı 2.0).",
        },

        download: {
            title: "İndir",
            intro: "macOS, Windows ve Linux için ücretsiz. Sürüm {version}.",
            introBefore: "İlk sürüm hazırlanıyor. macOS, Windows ve Linux için ücretsiz olacak.",
            textBefore: "Uygulama şimdiye kadar Apple Silicon'lu bir Mac'te, FTP, FTPS ve SFTP test sunucularıyla denendi. Windows ve Linux dosyaları, orada da denendikten sonra buraya gelecek.",
            demo: "Canlı demoyu görün",
            follow: "GitHub'da izleyin",
            systems: { mac: "macOS", windows: "Windows", linux: "Linux" },
            files: {
                macArm: "Apple Silicon",
                macIntel: "Intel",
                windowsSetup: "Kurulum",
                windowsMsi: "Windows Installer paketi",
                linuxDeb: "Debian paketi",
                linuxRpm: "RPM paketi",
                linuxAppImage: "AppImage",
            },
            notes: {
                mac: "Uygulama henüz bir sertifikayla imzalı değil, bu yüzden macOS bir kez sorar: \"Ozden Transfer açılamıyor\" derse Sistem Ayarları → Gizlilik ve Güvenlik'i açın ve Yine de Aç'a basın.",
                windows: "Kurulum dosyaları henüz bir sertifikayla imzalı değil: SmartScreen \"Windows bilgisayarınızı korudu\" derse Ek bilgi'ye, sonra Yine de çalıştır'a basın.",
                linux: "AppImage kendi WebKitGTK'sını taşır, bu yüzden daha büyüktür; çalışma izni verin: chmod +x Ozden*.AppImage",
            },
            allVersions: "Bütün sürümler ve notları GitHub'da",
            sourceTitle: "Ya da kaynaktan derleyin",
            sourceText: "Rust 1.90 ya da daha yenisi, bir C derleyicisi, Perl ve Tauri CLI ile:",
            sourceComment: "# bu sistemin kurulum dosyası, target/release/bundle/ içinde",
            copy: "Komutları kopyala",
            copied: "Kopyalandı",
        },

        made: {
            title: "Neyle yapıldı",
            intro: "Ozden Transfer'in penceresi basic.js ile ve OzdenUI bileşenlerinin minimal görünümüyle yazılmış bir sayfa. Bu site de aynı dosyalardan yapıldı.",
            items: [
                { name: "basic.js", text: "Bütün pencere düz JavaScript'le: HTML yok, yazılacak CSS yok, derleme adımı yok." },
                { name: "OzdenUI", text: "Bileşenler: iki dosya tablosu, kuyruk, alanlar, pencereler, menüler." },
                { name: "OzdenUI for Tauri", text: "Bunun gibi bir masaüstü uygulamasının şablonu. Kendi uygulamanızı ondan başlatın." },
                { name: "OzdenUI skill", text: "Yapay zekâ kodlama aracınıza (Claude Code, Codex, Cursor...) OzdenUI ile arayüz yapmayı öğretir." },
                { name: "Tauri ve Rust", text: "Masaüstü uygulaması, dosyalarla ve sunucuyla yapılan iş." },
            ],
        },

        footer: {
            author: "Yapan: Buğra Özden",
            appAI: "Uygulama: Codex (OpenAI) yardımıyla",
            siteAI: "Bu sayfa: Claude Code (Anthropic) yardımıyla",
            license: "Apache Lisansı 2.0",
            source: "Kaynak kod",
            sister: "Ozden DB, aynı ailenin veritabanı editörü",
        },
    },

};
