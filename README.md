<img src="docs/images/logo.png" width="72" alt="The logo of Ozden FTP: a folder with two arrows, one of them yellow, in a dark square">

# Ozden FTP

A small, free FTP, FTPS and SFTP client for macOS, Windows and Linux: the folder of your computer and the folder of
the server side by side, whole folders in a queue, and defaults that keep your files safe. It follows the light or
dark look of the system and opens in English or Turkish.

**[Download](https://github.com/bug7a/ozden-ftp/releases/latest)** · **[Website](https://bug7a.github.io/ozden-ftp/)**,
with a live demo of its real window

![Ozden FTP: a folder of the computer and a folder of the server](docs/images/window-light.png)

## Why Ozden FTP

- **Small**: the window is the web view of the system, and the work is done in Rust. No browser is packed into it.
- **Never half a file**: a copy is written under a temporary name and takes its own name only when it is whole.
- **Encrypted by default**: FTPS is the first choice, SFTP is one click away. Plain FTP works too, after it asks you.
- **Asked first**: a file with the same name, an SSH server met for the first time, a delete: each waits for your answer.

## Install

Download the file of your system from the [latest release](https://github.com/bug7a/ozden-ftp/releases/latest):

| System | File |
|---|---|
| macOS (Apple Silicon) | the `.dmg` that ends with `_aarch64.dmg` |
| macOS (Intel) | the `.dmg` that ends with `_x64.dmg` |
| Windows | the file that ends with `_x64-setup.exe`, or the `.msi` |
| Linux | the `.deb`, the `.rpm` or the `.AppImage` |

The apps are not signed with a certificate yet, so the system asks once:

- **macOS**: when it says that the app can not be opened, open System Settings → Privacy & Security and press
  **Open Anyway**.
- **Windows**: when SmartScreen says "Windows protected your PC", press **More info**, then **Run anyway**.
- **Linux**: the AppImage carries its own WebKitGTK, so it is larger. Give it the right to run:
  `chmod +x Ozden*.AppImage`.

## Getting started

1. Enter the host, the port, the username and the password. Write only the name of the server in the Host field, Ex:
   `ftp.example.com`.
2. FTPS, the default, uses explicit TLS on port 21. When the certificate of the server can not be verified, the
   connection stops. Plain FTP sends the password and the files without encryption: the app asks before it does.
3. The folder of your computer is on the left, the folder of the server on the right. Double-click a folder, or select
   it and press Enter, to open it. The up arrow goes one folder up. The folder button of the left pane opens the folder
   picker of the system.
4. **Upload** copies what you selected on the left, **Download** what you selected on the right, into the folder open in
   the other pane. You can also drag the selection onto the other pane. The source files stay as they are.
5. The folder button with a plus makes a new folder. Right-click the selected file or folder, or open the three-dot
   menu, to rename or delete it. A delete can not be undone; only files and empty folders can be deleted.

The status, the size copied and the errors are at the bottom of the window. The filter of a pane works only in its open
folder.

## Many files at once

- Click with ⌘ or Ctrl to select more than one file or folder, with Shift to select a range, and press ⌘+A or Ctrl+A to
  select every row shown. A selected folder is copied with everything in it, empty folders too. The contents of two
  folders with the same name are merged.
- Items dropped on the server pane from the file manager of your computer are uploaded after you check the destination
  and confirm. Links among them are skipped and counted.
- **Transfers** copies the files one after the other. The total grows while new subfolders are read. The speed and the
  time left belong to the file being copied. The arrow button folds the list.
- When a file with the same name is there, **Skip** is chosen first. You can also **Save as** a new name, **Replace**
  the destination, or copy **Only if newer**. On FTP and FTPS the app asks the server for the exact time of the file;
  when the server can not tell it, nothing is replaced by a comparison of dates. **Apply to remaining conflicts** works
  for every choice except a new name.
- **Cancel** stops the queue; the copies that are done stay. **Retry** runs the failed, canceled and waiting items
  again. After a lost connection, connect to the same server first. When the folders changed, the app asks to go back to
  the first pair of folders.

### An interrupted download

When the connection is lost while the app is open, the last unfinished download can be kept. To go on from there, the
part already downloaded must be larger than 64 KiB, and the server must tell the size and the time of the file.

The app checks the server, the paths, the size, the date and the SHA-256 digest of the temporary copy. It reads the
part already downloaded from the server again and compares it with the temporary copy, so going on can move as much
data over the network as a whole download; only the rest is written to the disk. When the contents differ, it stops
and the existing destination is kept. **Retry** then downloads the file from the start.

The unfinished copy is not kept when you clear the queue, start another download, connect to another server or close
the app. Canceled transfers and interrupted uploads start again from the beginning.

## Saved sites

- Enter the details of a connection and press **Save site**, then give it a name. Later, pick it from the list at the
  top left and connect. **Quick connect** is for a server that is not saved.
- Keeping the password is up to you: enter it before you connect, and check the keyring box when you save the site.
  Leave the field empty to use the kept password. To remove it, disconnect and uncheck the box in **Update site**. When
  a site is deleted, its keyring entry is deleted too.
- When you connect to a saved site again, both panes open the folders that were open last. **Bookmarks** gives a pair
  of folders a name, so one choice opens both. Changing the server of a site clears its folders, its bookmarks and its
  kept password.
- `sites.json` in the settings folder of the app holds the addresses, the usernames, the paths of the key files, the
  bookmarks, the last folders and the fingerprints of the servers you trusted. Keep in mind that this can be private
  when you share it.

## SFTP

1. Choose **SFTP** in the protocol list. The standard port is 22; change it when the server uses another one.
2. Connect with a password, or choose your key file with **Private key**. When the key is protected, enter its
   passphrase. The app does not keep the passphrase. A server that asks for the password as a question
   (keyboard-interactive) works too; a second question, Ex: a code, can not be answered.
3. On the first connection, compare the SHA-256 fingerprint with the one the administrator of the server gave you. When
   they are the same, press **Trust and connect**. From then on, the app checks the fingerprint for the same host and
   port. The trust of a server stays even when its site is deleted.
4. When the key of a server changed, the app shows the known and the new fingerprint and sends nothing before you
   answer. The server may have been set up again, but someone can also stand between you and it: press **Trust the new
   key** only after its administrator confirms the new fingerprint. A server that only got one more key of a better type
   is not asked about, because the app keeps asking for the type it knows.

## Limits

- Version 0.3.6 supports passive FTP, explicit FTPS and SFTP. Implicit FTPS is not supported. FTPS uses TLS 1.2: every
  data connection resumes the TLS session of the login (what vsftpd asks by default), so a server that accepts only
  TLS 1.3 can not be used. The next steps are in the [plan](plan.md) (Turkish).
- Transfers are written to a temporary file. To upload, the server must let you create and rename files. When an SFTP
  server refuses to replace a file with the standard rename, the atomic replace of OpenSSH is tried where the server
  has it. When the destination can not be replaced, use **Retry** with **Save as**. When the connection is lost or
  the app is closed during an upload, an `ozden-….part` file can stay on the server.
- Some FTP servers on Windows (IIS) do not let a file take a name that is in use. There the old file first gets the
  name `ozden-….old`, the new one takes its place, and the old one is deleted. For that moment the name is missing on
  the server. When the server refuses the second step, the old file gets its name back; when the connection is lost
  exactly there, it stays as `ozden-….old`: give it its name back or upload the file again.
- A server can have files it does not list: vsftpd hides the names that begin with a dot (`.htaccess`), and for a
  server on Windows `Index.html` and `index.html` are the same file. The app looks for the name before an upload and
  asks, as for every other file. The question has no date when the server does not tell it. On such a server a folder
  `images` goes into the `Images` that is there, and a rename can change only the letter case.
- An uploaded file or folder gets its name with whole letters: a Mac can save "ü" as two ("u" and its mark), which is
  another name for a server. When the server already has the name in the other spelling, that one is used.
- A replaced file keeps its permissions (Ex: 600 or 755). On FTP and FTPS, when the server shows them in its listing,
  the new file gets them with `SITE CHMOD`; when the server refuses, the file is not changed and you can upload it with
  **Save as**. An SFTP server is asked only when the new file has other permissions. A new downloaded file gets the
  normal permissions of your computer.
- Symbolic links and names the app does not support are skipped in the lists, and no file is uploaded over a link with
  the same name. When a line of an FTP listing can not be read at all, only a file whose name is in that line can not be
  uploaded. When the server has no MLSD, LIST is used.
- Some FTPS servers close a data connection without the end message of TLS. A listing is then taken when the server says
  it is complete, a download only when its size is right too; when such a server does not tell the size, the file is not
  saved.
- A folder transfer follows at most 128 levels of folders. A cancel can wait while the app waits for an answer of the
  network.

## Development

You need Rust 1.90 or newer, Perl (on Windows Strawberry Perl), a C compiler, the system packages Tauri 2 needs, and
the Tauri CLI for the installers. Run in the root of the project:

```sh
cargo run --locked
```

The app bundle of macOS:

```sh
cargo tauri build --bundles app -- --locked
```

It is made in `target/release/bundle/macos/Ozden FTP.app`. A local build is not signed for distribution by Apple.
The installers of every system are built by GitHub Actions when a version tag is pushed (`.github/workflows/build.yml`).

- `ui/`: the interface, with basic.js, Open Sans and the OzdenUI components it uses. It needs no npm and no build step.
  The HTML file opened in a browser can not reach your computer or a server by itself.
- `src-tauri/src/main.rs` runs the window, the IPC commands and the session. `files.rs` does the local work and the
  transfers through suppaftp, `batch.rs` the items of the queue, `download.rs` checks an interrupted download, `sftp.rs`
  the SSH connection and SFTP, `sites.rs` the profiles and the keyring.
- `vendor/ssh2/` is the crate ssh2 0.9.7 with two changed functions: an answer of a server that is not UTF-8 stopped
  the app. The note at the top of each changed file says what is different. `Cargo.toml` puts it in the place of the
  released crate.
- The checks in `checks/` use temporary folders and servers that only this computer can reach. They need Python 3 and
  OpenSSL.

```sh
cargo test --locked
python3 -m pip install --target .checks/python pyftpdlib pyOpenSSL
PYTHONPATH=.checks/python python3 checks/server.py
PYTHONPATH=.checks/python python3 checks/server.py --window
python3 -m pip install --target .checks/ssh asyncssh bcrypt
PYTHONPATH=.checks/ssh python3 checks/sftp.py
```

The first Python check tries folders, conflicts, a cancel, the end of an interrupted download, names in two spellings,
names and lines that can not be read, a closed data port, a data connection that ends without the TLS message, a server
that refuses to replace a file, one that ignores letter case and one that does not list `.htaccess` on FTP and FTPS. The second one tries a multiple
selection, the queue, a retry, a drop from the desktop and transfers both ways in the real Tauri window; the window
closes at the end. Only the temporary Rust test connection trusts the test certificate: the certificate store of the
system is not changed.

The SFTP check copies files on a temporary server with a password and with a key file protected by a passphrase. It
checks that an existing destination is replaced, that the first contents stay when the server refuses the change, that
a refused write (a full disk) is told apart from a lost connection, that a file deep in the folders lists only its own
folder, and that a trusted key is found among the RSA, ECDSA and Ed25519 keys of a server, while a changed key waits for
an answer.
All of them run on Windows too. When `openssl` does not find its settings there (the one of Strawberry Perl), set
`OPENSSL_CONF` to the `openssl.cnf` of Git (`C:\Program Files\Git\usr\ssl\openssl.cnf`).
The optional `cargo test --locked keyring_round_trip -- --ignored` makes one random test entry in the keyring of the
system, reads it and deletes it.

## License

Apache 2.0 · [LICENSE](LICENSE) · [NOTICE](NOTICE) · [Open Sans](ui/basic/font/open-sans/LICENSE.txt)

Ozden FTP is made by Buğra Özden, with the help of OpenAI Codex. Claude Code was used to develop the OzdenUI
components and the Tauri template.

The info button at the top right opens **About Ozden FTP**. Its **Licenses** part shows the
[licenses of the components](THIRD-PARTY-NOTICES.txt) offline. When the dependencies change, run
`cargo fetch --locked` and then `python3 tools/make-notices.py` in the root of the project.
