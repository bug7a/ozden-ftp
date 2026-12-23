// Bismillah
//
// files.rs — Ozden FTP v0.3.4
// One passive session and local file operations for the two panes.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

#[path = "batch.rs"]
pub mod batch;
#[path = "download.rs"]
mod download;
use batch::{Flow, CANCELED};
pub use download::Partial;
use sha2::{Digest, Sha256};
#[path = "sftp.rs"]
pub mod sftp;

use rustls::{pki_types::CertificateDer, ClientConfig};
use rustls_platform_verifier::Verifier;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
pub use suppaftp::RustlsFtpStream as Client;
use suppaftp::{
    list,
    types::{FileType, Response},
    FtpError, Mode, RustlsConnector, Status,
};
use tempfile::NamedTempFile;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const NETWORK: &str = "Connection lost. Reconnect to the server.";
const LOCAL: &str = "Check the local path, permissions and available space.";
const REMOTE: &str = "Server refused the operation. Check permissions and the file name.";
const INVALID: &str = "Choose a valid file name.";
const EXISTS: &str = "An item with that name already exists.";
const CONFLICT: &str = "File exists";
const OLD_FILE: &str =
    "The file could not be replaced. The old one is on the server under a name like ozden-….old.";
const TLS: &str = "TLS failed. Check the certificate and explicit FTPS support.";
const SPACE: &str = "The server is out of space.";
pub(crate) const PERMISSIONS: &str =
    "The server could not keep the permissions of the file. Retry with Save as.";
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
pub struct Login {
    host: String,
    port: u16,
    user: String,
    password: String,
    tls: bool,
}

#[derive(Serialize, Debug)]
pub struct Entry {
    name: String,
    directory: bool,
    size: u64,
    modified: u64,
    // The permission bits, when the listing shows them: a replaced file keeps them.
    #[serde(skip)]
    mode: Option<u32>,
}

#[derive(Serialize, Debug, Default)]
pub struct Listing {
    path: String,
    entries: Vec<Entry>,
    skipped: usize,
    // Symbolic links are not shown, but their names are known: a new file never takes one.
    #[serde(skip)]
    links: Vec<String>,
    // The lines nobody could read: one of them can be any name.
    #[serde(skip)]
    unread: Vec<String>,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Edit {
    Create { name: String },
    Rename { name: String, to: String },
    Delete { name: String, directory: bool },
}

fn valid(value: &str) -> bool {
    !value.chars().any(char::is_control)
}

// The names Windows keeps for its devices: CON, COM1, LPT9... with any ending ("com1.txt"). COM and LPT need
// their number: "comp" and "comb.png" are ordinary names.
#[cfg(any(windows, test))]
fn device_name(value: &str) -> bool {
    let base = value
        .split('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    let port = base
        .strip_prefix("COM")
        .or_else(|| base.strip_prefix("LPT"));
    matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || port.is_some_and(|number| {
            let mut digits = number.chars();
            matches!(digits.next(), Some('1'..='9' | '¹' | '²' | '³')) && digits.next().is_none()
        })
}

// Only a single leaf can cross from a server listing into a local operation.
fn leaf(value: &str) -> Result<&str> {
    if !valid(value)
        || value.trim().is_empty()
        || matches!(value, "." | "..")
        || value.contains(['/', '\\', ':'])
        || value.contains('\u{fffd}')
    {
        return Err(INVALID);
    }
    #[cfg(windows)]
    if value.ends_with([' ', '.']) || device_name(value) {
        return Err(INVALID);
    }
    Ok(value)
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn socket(address: SocketAddr) -> io::Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&address, Duration::from_secs(10))?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    Ok(stream)
}

fn server_error(error: FtpError) -> &'static str {
    match error {
        FtpError::UnexpectedResponse(response) => match response.status.code() {
            421 | 530 => NETWORK,
            425 | 426 => "Data connection failed. Check passive FTP support.",
            452 | 552 => SPACE,
            _ => REMOTE,
        },
        FtpError::SecureError(_) => TLS,
        _ => NETWORK,
    }
}

fn connect_socket(host: &str, port: u16) -> Result<TcpStream> {
    (host, port)
        .to_socket_addrs()
        .ok()
        .and_then(|mut addresses| addresses.find_map(|addr| socket(addr).ok()))
        .ok_or("Cannot reach the server. Check the host and port.")
}

fn tls_config(extra_roots: Vec<CertificateDer<'static>>) -> Result<Arc<ClientConfig>> {
    // WHY ring: it builds on every desktop without a C toolchain (as Ozden DB); the
    // post-quantum key exchange of aws-lc-rs is not offered by FTP servers.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = if extra_roots.is_empty() {
        Verifier::new(provider.clone())
    } else {
        Verifier::new_with_extra_roots(extra_roots, provider.clone())
    }
    .map_err(|_| TLS)?;
    // WHY TLS 1.2: every data connection must resume the session of the login, and rustls
    // uses a TLS 1.3 ticket once; an upload never reads the new ticket of the server, so a
    // few uploads use them up and the server refuses the next one. A 1.2 session resumes again and again.
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS12])
        .map_err(|_| TLS)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    Ok(Arc::new(config))
}

impl Login {
    pub fn from_target(target: crate::sites::Target, password: String) -> Self {
        Self {
            host: target.host,
            port: target.port,
            user: target.user,
            password,
            tls: target.protocol == crate::sites::Protocol::Ftps,
        }
    }

    pub fn open(self) -> Result<Client> {
        self.connect(vec![])
    }

    // The certificate is checked by the trust store of the system. One config for the
    // login and every data connection: its session cache lets them resume the session,
    // which vsftpd asks by default (require_ssl_reuse).
    fn connect(self, extra_roots: Vec<CertificateDer<'static>>) -> Result<Client> {
        if !valid(&self.host)
            || !valid(&self.user)
            || !valid(&self.password)
            || self.user.trim().is_empty()
            || self.host.is_empty()
            || self.port == 0
        {
            return Err("Check the host, port and username.");
        }
        let stream = connect_socket(&self.host, self.port)?;
        let peer = stream.peer_addr().map_err(|_| NETWORK)?;
        let mut client = Client::connect_with_stream(stream).map_err(server_error)?;
        if self.tls {
            let connector = RustlsConnector::from(tls_config(extra_roots)?);
            client = client.into_secure(connector, &self.host).map_err(|_| TLS)?;
        }
        client
            .login(self.user, self.password)
            .map_err(|error| match error {
                FtpError::UnexpectedResponse(_) => "Login failed. Check the username and password.",
                other => server_error(other),
            })?;
        client
            .transfer_type(FileType::Binary)
            .map_err(server_error)?;
        if peer.is_ipv6() {
            client.set_mode(Mode::ExtendedPassive);
        }
        // The data socket always goes to the host that accepted the login.
        // WHY the 425 of a server: the login works, only this port is closed (a firewall in front of the passive
        // ports). A plain connection error would say that the whole connection is lost.
        Ok(client.passive_stream_builder(move |address| {
            socket(SocketAddr::new(peer.ip(), address.port())).map_err(|_| {
                FtpError::UnexpectedResponse(Response::new(
                    Status::CannotOpenDataConnection,
                    Vec::new(),
                ))
            })
        }))
    }
}

// canonicalize() gives a verbatim path on Windows (\\?\C:\Users): it was shown in the pane and kept in the
// bookmarks as it is. The drive path without the prefix is the same folder (std adds it back to a long path).
fn without_verbatim(path: PathBuf) -> PathBuf {
    let Some(rest) = path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) else {
        return path;
    };
    if rest.as_bytes().get(1) == Some(&b':') {
        return PathBuf::from(rest);
    }
    path
}

pub fn local(path: &Path) -> Result<Listing> {
    let path = without_verbatim(path.canonicalize().map_err(|_| LOCAL)?);
    let mut listing = Listing {
        path: path.to_str().ok_or(LOCAL)?.to_owned(),
        ..Listing::default()
    };
    for item in fs::read_dir(path).map_err(|_| LOCAL)? {
        let item = item.map_err(|_| LOCAL)?;
        let name = item.file_name().to_string_lossy().to_string();
        let Ok(meta) = item.metadata() else {
            listing.skipped += 1;
            continue;
        };
        if leaf(&name).is_err() || !(meta.is_file() || meta.is_dir()) {
            listing.skipped += 1;
            continue;
        }
        listing.entries.push(Entry {
            name,
            directory: meta.is_dir(),
            size: meta.len(),
            modified: meta.modified().map(seconds).unwrap_or_default(),
            mode: None,
        });
    }
    Ok(listing)
}

pub fn open_local(current: &Path, target: &str) -> Result<Listing> {
    let path = match target {
        "" => current.to_owned(),
        ".." => current.parent().unwrap_or(current).to_owned(),
        other => current.join(leaf(other)?),
    };
    local(&path)
}

pub fn local_path(listing: &Listing) -> PathBuf {
    PathBuf::from(&listing.path)
}

// A fact of an MLSD line: "type=file;size=12;unix.mode=0644; name".
fn fact<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let (facts, _) = line.split_once("; ")?;
    facts.split(';').find_map(|fact| {
        let (key, value) = fact.split_once('=')?;
        key.eq_ignore_ascii_case(name).then_some(value)
    })
}

// The permission bits of a listing line: the unix.mode fact of MLSD, the "-rw-r--r--" of LIST.
fn line_mode(line: &str, machine: bool) -> Option<u32> {
    if machine {
        let value = fact(line, "unix.mode")?;
        return u32::from_str_radix(value, 8).ok().map(|mode| mode & 0o7777);
    }
    let bits = line.strip_prefix('-')?.get(..9)?.as_bytes();
    let mut mode = 0;
    for (index, &bit) in bits.iter().enumerate() {
        let flag = b"rwxrwxrwx"[index];
        let value = 0o400 >> index;
        let special = [0o4000, 0o2000, 0o1000][index / 3];
        mode |= match bit {
            b'-' => 0,
            b's' | b't' if flag == b'x' => value | special,
            b'S' | b'T' if flag == b'x' => special,
            bit if bit == flag => value,
            _ => return None,
        };
    }
    Some(mode)
}

// MLSD names a link with a type suppaftp does not read: type=OS.unix=slink:/target.
fn mlsd_link(line: &str) -> Option<&str> {
    let (facts, name) = line.split_once("; ")?;
    let facts = facts.to_ascii_lowercase();
    (facts.contains("type=os.unix=slink") || facts.contains("type=os.unix=symlink")).then_some(name)
}

fn read_lines(path: String, lines: Vec<String>, machine: bool) -> Listing {
    let mut listing = Listing {
        path,
        ..Listing::default()
    };
    for line in lines {
        // `ls -l` starts with "total 24"; some servers send it as the first line of LIST.
        if !machine
            && line
                .strip_prefix("total ")
                .is_some_and(|n| n.trim().parse::<u64>().is_ok())
        {
            continue;
        }
        // The folder itself and the one above it: a server may name them with their whole path.
        let kind = fact(&line, "type").unwrap_or_default().to_lowercase();
        if machine && matches!(kind.as_str(), "cdir" | "pdir") {
            continue;
        }
        let parsed = if machine {
            list::ListParser::parse_mlsd(&line)
        } else {
            // WHY not line.parse(): it ends with the MLSD parser, which takes any line as the name of a file.
            list::ListParser::parse_posix(&line).or_else(|_| list::ListParser::parse_dos(&line))
        };
        let Ok(file) = parsed else {
            match mlsd_link(&line).filter(|_| machine) {
                Some(name) if leaf(name).is_ok() => listing.links.push(name.to_owned()),
                Some(_) => listing.skipped += 1,
                None => {
                    listing.skipped += 1;
                    listing.unread.push(line);
                }
            }
            continue;
        };
        if matches!(file.name(), "." | "..") {
            continue;
        }
        if leaf(file.name()).is_err() {
            listing.skipped += 1;
            continue;
        }
        if file.is_symlink() {
            listing.links.push(file.name().to_owned());
            continue;
        }
        listing.entries.push(Entry {
            name: file.name().to_owned(),
            directory: file.is_directory(),
            size: file.size() as u64,
            modified: seconds(file.modified()),
            mode: line_mode(&line, machine),
        });
    }
    listing
}

// WHY: some FTPS servers close a data connection without the goodbye of TLS (close_notify). rustls calls that an
// error, because the data can also be cut there. It is an end here, and `cut` says it has to be proved: by the
// "226 complete" of the server on the other connection, and for a file by its size.
struct Data<R> {
    source: R,
    cut: bool,
}

impl<R: Read> Read for Data<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.source.read(buffer) {
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                self.cut = true;
                Ok(0)
            }
            other => other,
        }
    }
}

fn lines(client: &mut Client, command: &str) -> std::result::Result<Vec<String>, FtpError> {
    let started = [Status::AboutToSend, Status::AlreadyOpen];
    let (_, source) = client.custom_data_command(command, &started)?;
    let mut data = Data { source, cut: false };
    let mut bytes = vec![];
    let read = data.read_to_end(&mut bytes);
    data.source.finish()?;
    read.map_err(FtpError::ConnectionError)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

pub(crate) fn entries(client: &mut Client) -> Result<Listing> {
    let path = client.pwd().map_err(server_error)?;
    let (lines, machine) = match lines(client, "MLSD") {
        Ok(lines) => (lines, true),
        Err(FtpError::UnexpectedResponse(response))
            if matches!(response.status.code(), 500..=504 | 550) =>
        {
            (lines(client, "LIST").map_err(server_error)?, false)
        }
        Err(error) => return Err(server_error(error)),
    };
    Ok(read_lines(path, lines, machine))
}

pub fn remote(client: &mut Client, target: &str) -> Result<Listing> {
    if target.is_empty() {
        return entries(client);
    }
    let previous = client.pwd().map_err(server_error)?;
    if target == ".." {
        client.cdup().map_err(server_error)?;
    } else {
        let destination = if target.starts_with('/') && valid(target) {
            target
        } else {
            leaf(target)?
        };
        client.cwd(destination).map_err(server_error)?;
    }
    // A failed listing must not leave the visible folder pointing at another directory.
    let result = entries(client);
    if result.is_err() && (!valid(&previous) || client.cwd(previous).is_err()) {
        return Err(NETWORK);
    }
    result
}

fn local_target(path: &Path, replace: bool) -> Result<()> {
    match path.symlink_metadata() {
        Ok(meta) if !meta.is_file() => Err(EXISTS),
        Ok(_) if !replace => Err(CONFLICT),
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(local_error(&err)),
        _ => Ok(()),
    }
}

fn local_error(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::AlreadyExists => EXISTS,
        io::ErrorKind::DirectoryNotEmpty => "The folder is not empty.",
        io::ErrorKind::InvalidFilename => INVALID,
        _ => LOCAL,
    }
}

// A rename has no question about the file that is there: its name is taken.
fn taken(error: &'static str) -> &'static str {
    if error == CONFLICT {
        EXISTS
    } else {
        error
    }
}

// A disk that ignores case (macOS, Windows) finds the file itself under its new spelling:
// "index.html" to "Index.html" is a rename, not another item with that name.
fn other_case(name: &str, to: &str) -> bool {
    name != to && name.to_lowercase() == to.to_lowercase()
}

fn case_only(folder: &Path, name: &str, to: &str) -> bool {
    other_case(name, to)
        && fs::read_dir(folder)
            .is_ok_and(|mut items| !items.any(|item| item.is_ok_and(|item| item.file_name() == to)))
}

pub fn edit_local(path: &Path, edit: Edit) -> Result<()> {
    match edit {
        Edit::Create { name } => fs::create_dir(path.join(leaf(&name)?)),
        Edit::Rename { name, to } => {
            let destination = path.join(leaf(&to)?);
            if !case_only(path, leaf(&name)?, &to) {
                local_target(&destination, false).map_err(taken)?;
            }
            fs::rename(path.join(&name), destination)
        }
        Edit::Delete { name, directory } => {
            let item = path.join(leaf(&name)?);
            if directory {
                fs::remove_dir(item)
            } else {
                fs::remove_file(item)
            }
        }
    }
    .map_err(|error| local_error(&error))
}

// The file of the listing that an upload replaces. None: the listing does not have the name.
fn check_listed<'a>(listing: &'a Listing, name: &str, replace: bool) -> Result<Option<&'a Entry>> {
    if let Some(item) = listing.entries.iter().find(|item| item.name == name) {
        if item.directory {
            return Err(EXISTS);
        }
        if !replace {
            return Err(CONFLICT);
        }
        return Ok(Some(item));
    }
    if listing.links.iter().any(|link| link == name) {
        return Err(EXISTS);
    }
    // A name that was read but is not supported can never be this one. A line that could not be read can be.
    if listing.unread.iter().any(|line| line.contains(name)) {
        return Err("Cannot verify the destination. The listing is incomplete.");
    }
    Ok(None)
}

fn check_target(client: &mut Client, name: &str, replace: bool) -> Result<Listing> {
    let listing = entries(client)?;
    if check_listed(&listing, name, replace)?.is_none() && !replace && client.size(name).is_ok() {
        return Err(CONFLICT);
    }
    Ok(listing)
}

// WHY: a listing can leave a file out. vsftpd does not show ".htaccess", and a server on Windows has "Index.html"
// when it shows "index.html". SIZE finds such a file; its own line tells a link and the permissions.
fn unlisted(client: &mut Client, here: &Listing, name: &str) -> Result<Option<Entry>> {
    if check_listed(here, name, true)?.is_some() || client.size(name).is_err() {
        return Ok(None);
    }
    Ok(Some(Entry {
        name: name.to_owned(),
        directory: false,
        size: 0,
        modified: 0,
        mode: own_mode(client, name)?,
    }))
}

// The permission bits in the line of the file itself; a link is refused.
fn own_mode(client: &mut Client, name: &str) -> Result<Option<u32>> {
    let lines = lines(client, &format!("LIST {name}")).unwrap_or_default();
    let found = read_lines(String::new(), lines, false);
    let same = |other: &str| other.to_lowercase() == name.to_lowercase();
    if found.links.iter().any(|link| same(link)) {
        return Err(EXISTS);
    }
    let line = found.entries.iter().find(|item| same(&item.name));
    Ok(line.and_then(|item| item.mode))
}

// Whether the server opens the name as a folder of `here`. A link can lead to another path.
fn opens(client: &mut Client, here: &Listing, name: &str) -> Result<bool> {
    if !valid(&here.path) || client.cwd(name).is_err() {
        return Ok(false);
    }
    let path = client.pwd();
    client.cwd(&here.path).map_err(|_| NETWORK)?;
    let expected = format!("{}/{name}", here.path.trim_end_matches('/'));
    Ok(path.is_ok_and(|path| path.to_lowercase() == expected.to_lowercase()))
}

// The folder of an upload. One the listing does not show (".well-known") can be there already.
fn make_folder(client: &mut Client, here: &Listing, name: String) -> Result<()> {
    let linked = here.links.contains(&name);
    match edit_remote(client, Edit::Create { name: name.clone() }) {
        Err(error) if error != NETWORK && !linked && opens(client, here, &name)? => Ok(()),
        result => result,
    }
}

// A new upload gets the default mode of the server (644): a replaced private file
// (600) would be readable by every account, a script (755) would stop running.
fn keep_mode(client: &mut Client, listing: &Listing, temporary: &str, mode: u32) -> Result<()> {
    let uploaded = listing.entries.iter().find(|item| item.name == temporary);
    // WHY: the mode of an unlisted file comes from LIST. A server whose MLSD has none (FileZilla Server) is asked in
    // the same way for the new one: it has no CHMOD, and both files show the same bits there.
    let shown = match uploaded.and_then(|item| item.mode) {
        None => own_mode(client, temporary)?,
        shown => shown,
    };
    if shown == Some(mode) {
        return Ok(());
    }
    match client.site(format!("CHMOD {mode:o} {temporary}")) {
        Ok(_) => Ok(()),
        Err(FtpError::UnexpectedResponse(_)) => Err(PERMISSIONS),
        Err(error) => Err(server_error(error)),
    }
}

pub fn edit_remote(client: &mut Client, edit: Edit) -> Result<()> {
    match edit {
        Edit::Create { name } => client.mkdir(leaf(&name)?),
        Edit::Rename { name, to } => {
            let here = entries(client)?;
            check_listed(&here, leaf(&to)?, false).map_err(taken)?;
            // SIZE finds a file that is not listed. On a server that ignores case it is the file itself.
            let itself =
                other_case(&name, &to) && here.entries.iter().any(|item| item.name == name);
            if !itself && client.size(&to).is_ok() {
                return Err(EXISTS);
            }
            client.rename(leaf(&name)?, &to)
        }
        Edit::Delete { name, directory } => {
            if directory {
                client.rmdir(leaf(&name)?)
            } else {
                client.rm(leaf(&name)?)
            }
        }
    }
    .map_err(server_error)
}

// WHY: some servers on Windows (IIS) refuse a rename onto a name that is taken. There the old file steps aside, and it
// is deleted only after the new one has the name; when that is refused, it gets its name back.
fn rename_over(client: &mut Client, temporary: &str, name: &str) -> Result<()> {
    let refused = match client.rename(temporary, name).map_err(server_error) {
        Err(error) if error != NETWORK => error,
        result => return result,
    };
    // A name nobody can guess: a web server can show the text of an old script to everybody.
    let old = format!("ozden-{}.old", uuid::Uuid::new_v4());
    match client.rename(name, old.as_str()).map_err(server_error) {
        Err(NETWORK) => return Err(NETWORK),
        Err(_) => return Err(refused),
        Ok(()) => (),
    }
    if let Err(error) = client.rename(temporary, name).map_err(server_error) {
        let back = client.rename(old.as_str(), name);
        return Err(back.map_or(OLD_FILE, |()| error));
    }
    let _ = client.rm(&old);
    Ok(())
}

// `here` is the listing of the current folder, read for this job a moment ago (an upload added what it left out).
fn transfer(
    client: &mut Client,
    path: &Path,
    name: &str,
    replace: bool,
    here: &Listing,
    flow: &mut Flow<'_>,
) -> Result<u64> {
    if flow.job.upload {
        if !path.symlink_metadata().map_err(|_| LOCAL)?.is_file() {
            return Err(LOCAL);
        }
        let source = File::open(path).map_err(|_| LOCAL)?;
        let expected = source.metadata().map_err(|_| LOCAL)?.len();
        let mode = check_listed(here, name, replace)?.and_then(|item| item.mode);
        let temporary = format!("ozden-{}.part", uuid::Uuid::new_v4());
        let send = |client: &mut Client| -> Result<u64> {
            let mut data = client.put_with_stream(&temporary).map_err(server_error)?;
            let sent = match flow.copy(source, &mut data, 0, None) {
                Err(CANCELED) => {
                    let _ = data.finish();
                    return Err(CANCELED);
                }
                // The server may have closed the data socket with a reason (552: no space left).
                Err(error) => return Err(data.finish().err().map_or(error, server_error)),
                Ok(sent) => sent,
            };
            data.finish().map_err(server_error)?;
            if expected != sent {
                return Err("File size changed during transfer.");
            }
            let listing = check_target(client, name, replace)?;
            if let Some(mode) = mode {
                keep_mode(client, &listing, &temporary, mode)?;
            }
            flow.check()?;
            if replace {
                rename_over(client, &temporary, name)?;
            } else {
                client
                    .rename(temporary.as_str(), name)
                    .map_err(server_error)?;
            }
            Ok(sent)
        };
        let result = send(client);
        if result.is_err() {
            let _ = client.rm(&temporary);
        }
        return result;
    }
    local_target(path, replace)?;
    let size = client.size(name).ok().map(|value| value as u64);
    let stamp = client.mdtm(name).ok().map(|date| date.to_string());
    let source = format!("{}/{}", client.pwd().map_err(server_error)?, name);
    let partial = Partial::open(flow, path, source, size, stamp.clone())?;
    let source = client.retr_as_stream(name).map_err(server_error)?;
    let mut data = Data { source, cut: false };
    let received = partial.receive(&mut data, flow);
    let cut = data.cut;
    // WHY: a download left early over TLS ends with a goodbye (close_notify). FileZilla Server often answers nothing
    // after it (41 of 80 tries), and the whole connection was lost 20 s later. A socket that is just cut it answers.
    if received.is_err() {
        let _ = data.source.get_ref().get_ref().shutdown(Shutdown::Both);
    }
    // Closing the data socket also stops an early download. Consume exactly
    // its completion reply. A separate ABOR after EOF leaves an extra reply.
    match data.source.finish() {
        Ok(()) => (),
        // When the app itself stopped (a cancel, another file, a full disk), its reason counts: every server has its
        // own number for a closed data socket.
        Err(FtpError::UnexpectedResponse(reply))
            if received
                .as_ref()
                .is_err_and(|&error| error != NETWORK || reply.status.code() == 426) => {}
        Err(err) => return Err(server_error(err)),
    }
    let partial = received?;
    if cut && size != Some(partial.size()) {
        return Err(NETWORK);
    }
    if stamp.is_some() && client.mdtm(name).ok().map(|date| date.to_string()) != stamp {
        return Err(download::CHANGED);
    }
    partial.finish(replace, flow)
}

fn finish_download(
    temporary: NamedTempFile,
    path: &Path,
    replace: bool,
    count: u64,
    expected: Option<u64>,
) -> Result<u64> {
    if expected.is_some_and(|size| size != count) {
        return Err("File size changed during transfer.");
    }
    if replace {
        local_target(path, true)?;
        // The replaced file keeps its permissions (a script stays runnable).
        #[cfg(unix)]
        if let Ok(meta) = path.symlink_metadata() {
            temporary
                .as_file()
                .set_permissions(meta.permissions())
                .map_err(|_| LOCAL)?;
        }
        temporary.persist(path).map_err(|_| LOCAL)?;
        return Ok(count);
    }
    let Err(err) = temporary.persist_noclobber(path) else {
        return Ok(count);
    };
    if err.error.kind() == io::ErrorKind::AlreadyExists {
        return Err(CONFLICT);
    }
    // Some disks (exFAT) cannot rename without replacing: claim the name with an
    // empty file, then replace only that one. The content still arrives whole.
    match File::options().write(true).create_new(true).open(path) {
        Ok(_) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Err(CONFLICT),
        Err(_) => return Err(LOCAL),
    }
    if err.file.persist(path).is_err() {
        let _ = fs::remove_file(path);
        return Err(LOCAL);
    }
    Ok(count)
}

#[cfg(test)]
#[path = "checks.rs"]
mod checks;
