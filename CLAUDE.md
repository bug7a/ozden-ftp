# Ozden FTP development

The standalone Cargo workspace is here. Keep the Tauri frontend in `ui/` and filesystem and network operations in Rust. Use the local basic.js and OzdenUI Minimal copies. Put interface text in `tx()` and add Turkish to `ui/texts.js`. See `README.md` for the loopback and native window checks.

Keep the bundle identifier and the keyring service `io.github.bug7a.ozden-transfer` although the app is Ozden FTP: the saved sites and the passwords of the people who installed v0.3.2 are found by them. Change only the visible name.

The icons come from one picture, `logo/ozden-ftp.png`: after a change of it run `tools/make-icons.sh`, never edit the files of `src-tauri/icons/` by hand. Only macOS wants room around the square (`icon.icns`); on Windows and Linux it goes from edge to edge. The first PNG of `bundle.icon` is the icon of the window on Linux: the 128 px one stays first.

The window is made hidden and shown by `show_window()` of `src-tauri/src/main.rs` in the ground of the page, so a dark system sees no white window. A new `paper` in `ui/view.js` goes there too.

## Screenshots in the OzdenUI checkout

Use OzdenUI's existing screenshot tool. Its root is the parent of the tool folder. To keep captures in this project, copy the two tool files into a local ignored directory on first use and set the root of that copy to this project.

```sh
mkdir -p .checks/test
cp ../../test/screenshot.js ../../test/_chrome.js .checks/test/
node -e 'const fs = require("fs"), file = ".checks/test/_chrome.js"; const text = fs.readFileSync(file, "utf8"); fs.writeFileSync(file, text.replace("path.resolve(__dirname, \"..\")", "path.resolve(__dirname, \"..\", \"..\")"))'
export NODE_PATH="../../__video/node_modules"
node .checks/test/screenshot.js 'ui/index.html?lang=tr&light' --width 1120 --height 660 --init "$(cat checks/preview.js)" --run 'await preview()' --name ozden-ftp --cut
node .checks/test/screenshot.js 'ui/index.html?lang=en&dark' --width 920 --height 510 --init "$(cat checks/preview.js)" --name ozden-ftp-dark --cut
```

The fixture supplies sample data only in the browser. The desktop app never loads it. Keep screenshots in `_screenshots/`.
