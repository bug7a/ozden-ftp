// Bismillah
//
// files.rs — Ozden FTP v0.3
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

use native_tls::TlsConnector;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};
use suppaftp::{
    list, types::FileType, FtpError, Mode, NativeTlsConnector, NativeTlsFtpStream as Client,
};
use tempfile::NamedTempFile;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const NETWORK: &str = "Connection lost. Reconnect to the server.";
const LOCAL: &str = "Check the local path, permissions and available space.";
const REMOTE: &str = "Server refused the operation. Check permissions and the file name.";
const INVALID: &str = "Choose a valid file name.";
const EXISTS: &str = "An item with that name already exists.";
const CONFLICT: &str = "File exists";
const TLS: &str = "TLS failed. Check the certificate and explicit FTPS support.";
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
}

#[derive(Serialize, Debug)]
pub struct Listing {
    path: String,
    entries: Vec<Entry>,
    skipped: usize,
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
    {
        let base = value
            .split('.')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if value.ends_with([' ', '.'])
            || matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (base.starts_with("COM") || base.starts_with("LPT")) && base.len() == 4
        {
            return Err(INVALID);
        }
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
        self.connect(TlsConnector::builder())
    }

    fn connect(self, builder: native_tls::TlsConnectorBuilder) -> Result<Client> {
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
            let connector = NativeTlsConnector::from(builder.build().map_err(|_| TLS)?);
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
        Ok(client.passive_stream_builder(move |address| {
            socket(SocketAddr::new(peer.ip(), address.port())).map_err(FtpError::ConnectionError)
        }))
    }
}

pub fn local(path: &Path) -> Result<Listing> {
    let path = path.canonicalize().map_err(|_| LOCAL)?;
    let mut listing = Listing {
        path: path.to_str().ok_or(LOCAL)?.to_owned(),
        entries: vec![],
        skipped: 0,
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

fn entries(client: &mut Client) -> Result<Listing> {
    let path = client.pwd().map_err(server_error)?;
    let (lines, machine) = match client.mlsd(None) {
        Ok(lines) => (lines, true),
        Err(FtpError::UnexpectedResponse(response))
            if matches!(response.status.code(), 500..=504 | 550) =>
        {
            (client.list(None).map_err(server_error)?, false)
        }
        Err(error) => return Err(server_error(error)),
    };
    let mut listing = Listing {
        path,
        entries: vec![],
        skipped: 0,
    };
    for line in lines {
        let parsed = if machine {
            list::ListParser::parse_mlsd(&line)
        } else {
            line.parse::<list::File>()
        };
        let Ok(file) = parsed else {
            listing.skipped += 1;
            continue;
        };
        if matches!(file.name(), "." | "..") {
            continue;
        }
        if file.is_symlink() || leaf(file.name()).is_err() {
            listing.skipped += 1;
            continue;
        }
        listing.entries.push(Entry {
            name: file.name().to_owned(),
            directory: file.is_directory(),
            size: file.size() as u64,
            modified: seconds(file.modified()),
        });
    }
    Ok(listing)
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
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(LOCAL),
        _ => Ok(()),
    }
}

pub fn edit_local(path: &Path, edit: Edit) -> Result<()> {
    match edit {
        Edit::Create { name } => fs::create_dir(path.join(leaf(&name)?)),
        Edit::Rename { name, to } => {
            let destination = path.join(leaf(&to)?);
            local_target(&destination, false).map_err(|_| EXISTS)?;
            fs::rename(path.join(leaf(&name)?), destination)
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
    .map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists => EXISTS,
        io::ErrorKind::DirectoryNotEmpty => "The folder is not empty.",
        _ => LOCAL,
    })
}

fn remote_target(client: &mut Client, name: &str, replace: bool) -> Result<()> {
    let listing = entries(client)?;
    if let Some(item) = listing.entries.iter().find(|item| item.name == name) {
        if item.directory {
            return Err(EXISTS);
        }
        if !replace {
            return Err(CONFLICT);
        }
    } else if listing.skipped > 0 {
        return Err("Cannot verify the destination. The listing is incomplete.");
    } else if client.size(name).is_ok() && !replace {
        return Err(CONFLICT);
    }
    Ok(())
}

pub fn edit_remote(client: &mut Client, edit: Edit) -> Result<()> {
    match edit {
        Edit::Create { name } => client.mkdir(leaf(&name)?),
        Edit::Rename { name, to } => {
            if let Err(error) = remote_target(client, leaf(&to)?, false) {
                return Err(if error == CONFLICT { EXISTS } else { error });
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

fn transfer(
    client: &mut Client,
    path: &Path,
    name: &str,
    replace: bool,
    flow: &mut Flow<'_>,
) -> Result<u64> {
    if flow.job.upload {
        if !path.symlink_metadata().map_err(|_| LOCAL)?.is_file() {
            return Err(LOCAL);
        }
        let source = File::open(path).map_err(|_| LOCAL)?;
        let expected = source.metadata().map_err(|_| LOCAL)?.len();
        remote_target(client, name, replace)?;
        let temporary = format!("ozden-{}.part", uuid::Uuid::new_v4());
        let send = |client: &mut Client| -> Result<u64> {
            let mut data = client.put_with_stream(&temporary).map_err(server_error)?;
            let sent = flow.copy(source, &mut data, 0, None);
            if matches!(sent, Err(CANCELED)) {
                let _ = data.finish();
                return Err(CANCELED);
            }
            let sent = sent?;
            data.finish().map_err(server_error)?;
            if expected != sent {
                return Err("File size changed during transfer.");
            }
            remote_target(client, name, replace)?;
            flow.check()?;
            client
                .rename(temporary.as_str(), name)
                .map_err(server_error)?;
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
    let mut partial = Partial::open(flow, path, source, size, stamp.clone())?;
    let offset = partial.offset();
    if offset > 0 {
        let supported = client.feat().is_ok_and(|features| {
            features.iter().any(|(key, value)| {
                key.eq_ignore_ascii_case("REST")
                    && value
                        .as_ref()
                        .is_some_and(|mode| mode.eq_ignore_ascii_case("STREAM"))
            })
        });
        if supported {
            // Some servers advertise REST but reject it for individual files.
            let start = usize::try_from(offset).map_err(|_| LOCAL)?;
            match client.resume_transfer(start).map_err(server_error) {
                Ok(()) => (),
                Err(REMOTE) => partial.restart()?,
                Err(error) => return Err(error),
            }
        } else {
            partial.restart()?;
        }
    }
    let mut data = match client.retr_as_stream(name) {
        Err(FtpError::UnexpectedResponse(_)) if partial.offset() > 0 => {
            partial.restart()?;
            client.retr_as_stream(name).map_err(server_error)?
        }
        result => result.map_err(server_error)?,
    };
    let received = partial.receive(&mut data, flow);
    if matches!(received, Err(CANCELED | download::CHANGED)) {
        let _ = client.abort(data);
        return received.map(|_| 0);
    }
    let partial = received?;
    data.finish().map_err(server_error)?;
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
        temporary.persist(path).map_err(|_| LOCAL)?;
    } else {
        temporary.persist_noclobber(path).map_err(|err| {
            if err.error.kind() == io::ErrorKind::AlreadyExists {
                CONFLICT
            } else {
                LOCAL
            }
        })?;
    }
    Ok(count)
}

#[cfg(test)]
#[path = "checks.rs"]
mod checks;
