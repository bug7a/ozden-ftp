// Bismillah
//
// sftp.rs — Ozden FTP v0.3.4
// SSH host verification, file operations and streaming transfers.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

#[path = "replace.rs"]
mod replace;

use super::*;
use crate::sites::{HostKey, Store, Target};
use base64::{engine::general_purpose::STANDARD_NO_PAD, Engine};
use ssh2::{
    ErrorCode, FileStat, HashType, KeyboardInteractivePrompt, MethodType, OpenFlags, OpenType,
    Prompt, RenameFlags, Session, Sftp,
};

const STOPPED: &str = "The server stopped writing the file. Check its free space and quota.";
// LIBSSH2_ERROR_SFTP_PROTOCOL: the server answered the request with an error status.
const ANSWERED: ErrorCode = ErrorCode::Session(-31);

pub struct Ssh {
    channel: Sftp,
    session: Session,
    cwd: PathBuf,
}

fn text(path: &Path) -> Result<String> {
    Ok(path.to_str().ok_or(REMOTE)?.replace('\\', "/"))
}

fn error(err: ssh2::Error) -> &'static str {
    match err.code() {
        ErrorCode::SFTP(6 | 7) | ErrorCode::Session(_) => NETWORK,
        _ => REMOTE,
    }
}

// A server without the "password" method asks for it as a question (PAM, FreeBSD).
struct Password<'a>(Option<&'a str>);

impl KeyboardInteractivePrompt for Password<'_> {
    // The first hidden question is the password. A second one (a code) is not known here, so it stays empty.
    fn prompt(&mut self, _user: &str, _text: &str, questions: &[Prompt<'_>]) -> Vec<String> {
        questions
            .iter()
            .map(|question| match question.echo {
                true => String::new(),
                false => self.0.take().unwrap_or_default().to_owned(),
            })
            .collect()
    }
}

// One try with the method the server names: a second try would count as another wrong password there.
fn sign_in(ssh: &Session, user: &str, password: &str) -> std::result::Result<(), ssh2::Error> {
    let methods = ssh.auth_methods(user).unwrap_or_default().to_owned();
    if ssh.authenticated() {
        return Ok(());
    }
    let has = |name: &str| methods.split(',').any(|method| method == name);
    if has("keyboard-interactive") && !has("password") {
        return ssh.userauth_keyboard_interactive(user, &mut Password(Some(password)));
    }
    ssh.userauth_password(user, password)
}

// The type is the first text of the key itself: its length, then "ssh-ed25519".
fn key_kind(key: &[u8]) -> Option<String> {
    let (length, rest) = key.split_at_checked(4)?;
    let name = rest.get(..u32::from_be_bytes(length.try_into().ok()?) as usize)?;
    String::from_utf8(name.to_vec()).ok()
}

// The methods a key can sign with have its name, but an RSA key has newer ones too.
fn signs(method: &str, kind: &str) -> bool {
    method == kind || (kind == "ssh-rsa" && method.starts_with("rsa-sha2-"))
}

// A server has a key of each type (RSA, ECDSA, Ed25519), each with its own fingerprint, and shows one of them:
// the type that is asked for first.
fn greet(target: &Target, kind: &str) -> Result<(Session, HostKey)> {
    const UNREADABLE: &str = "No server fingerprint.";
    let mut ssh = Session::new().map_err(|_| NETWORK)?;
    ssh.set_timeout(TIMEOUT.as_millis() as u32);
    if !kind.is_empty() {
        let mut methods = ssh
            .supported_algs(MethodType::HostKey)
            .map_err(|_| UNREADABLE)?;
        methods.sort_by_key(|method| !signs(method, kind));
        ssh.method_pref(MethodType::HostKey, &methods.join(","))
            .map_err(|_| UNREADABLE)?;
    }
    ssh.set_tcp_stream(connect_socket(&target.host, target.port)?);
    ssh.handshake()
        .map_err(|_| "SSH handshake failed. Check the host and port.")?;
    let hash = ssh.host_key_hash(HashType::Sha256).ok_or(UNREADABLE)?;
    let key = HostKey {
        fingerprint: format!("SHA256:{}", STANDARD_NO_PAD.encode(hash)),
        kind: ssh
            .host_key()
            .and_then(|(key, _)| key_kind(key))
            .ok_or(UNREADABLE)?,
    };
    Ok((ssh, key))
}

// OpenSSH asks first for the type it knows, so a better key the server got later is not a changed key.
// WHY the second part: an older version saved no type, and on Windows it could only read RSA keys. Such a
// trusted key is looked for among the other keys of the server before anyone hears that it changed.
fn meet(store: &Store, target: &Target) -> Result<(Session, HostKey)> {
    let known = store.known(target)?.unwrap_or_default();
    let first = greet(target, &known.kind)?;
    let trusted = known.fingerprint.is_empty() || known.fingerprint == first.1.fingerprint;
    if trusted || !known.kind.is_empty() {
        return Ok(first);
    }
    for kind in ["ssh-rsa", "ecdsa-sha2-nistp256"] {
        let other = greet(target, kind)?;
        if other.1.fingerprint == known.fingerprint {
            return Ok(other);
        }
    }
    Ok(first)
}

impl Ssh {
    pub fn open(
        store: &Store,
        target: &Target,
        id: Option<&str>,
        password: String,
        approval: Option<&str>,
    ) -> std::result::Result<Self, String> {
        target.validate()?;
        let (ssh, key) = meet(store, target)?;
        // No password lookup or client key use until this exact host key is trusted.
        store.verify(target, &key, approval)?;
        let secret = store.password(id, target, password)?;
        if target.key.is_empty() {
            sign_in(&ssh, &target.user, &secret)
                .map_err(|_| "Login failed. Check the username and password.")?;
        } else {
            let phrase = (!secret.is_empty()).then_some(secret.as_str());
            ssh.userauth_pubkey_file(&target.user, None, Path::new(&target.key), phrase)
                .map_err(|_| "Check the private key, passphrase and username.")?;
        }
        let channel = ssh.sftp().map_err(|_| "The server did not start SFTP.")?;
        let cwd = channel.realpath(Path::new(".")).map_err(error)?;
        Ok(Self {
            channel,
            session: ssh,
            cwd,
        })
    }

    pub fn browse(&mut self, target: &str) -> Result<Listing> {
        let path = match target {
            "" => self.cwd.clone(),
            ".." => self.cwd.parent().unwrap_or(&self.cwd).to_owned(),
            other if other.starts_with('/') && valid(other) => PathBuf::from(other),
            other => self.cwd.join(leaf(other)?),
        };
        let cwd = self.channel.realpath(&path).map_err(error)?;
        self.list(cwd)
    }

    pub(super) fn folder(&self) -> Result<String> {
        text(&self.cwd)
    }

    // Only this app knows the current folder of an SFTP session: the server is not asked.
    pub(super) fn return_to(&mut self, folder: &str) {
        self.cwd = PathBuf::from(folder);
    }

    // The folder of a transfer. Its path may have other letters than on a disk that ignores case; a link on the way
    // leads to another path, and nothing is copied there.
    pub(super) fn enter(&mut self, path: &str) -> Result<Listing> {
        let cwd = self.channel.realpath(Path::new(path)).map_err(error)?;
        let plain = |path: &str| batch::composed(path).to_lowercase();
        if plain(&text(&cwd)?) != plain(path) {
            return Err(REMOTE);
        }
        self.list(cwd)
    }

    fn list(&mut self, cwd: PathBuf) -> Result<Listing> {
        let mut listing = Listing {
            path: text(&cwd)?,
            ..Listing::default()
        };
        for (path, meta) in self.channel.readdir(&cwd).map_err(error)? {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if leaf(name).is_err() || (!meta.is_file() && !meta.is_dir()) {
                listing.skipped += 1;
                continue;
            }
            listing.entries.push(Entry {
                name: name.to_owned(),
                directory: meta.is_dir(),
                size: meta.size.unwrap_or_default(),
                modified: meta.mtime.unwrap_or_default(),
                mode: meta.perm.map(|mode| mode & 0o7777),
            });
        }
        self.cwd = cwd;
        Ok(listing)
    }

    // A copy can end because the server refused the data (a full disk), not because it is gone: then the
    // session goes on, and the person reads the real reason.
    fn reason(&self, error: &'static str, refused: &'static str) -> &'static str {
        let last = ssh2::Error::last_session_error(&self.session);
        if error == NETWORK && last.is_some_and(|last| last.code() == ANSWERED) {
            return refused;
        }
        error
    }

    fn destination(&self, path: &Path, replace: bool) -> Result<()> {
        match self.channel.lstat(path) {
            Err(err) if err.code() == ErrorCode::SFTP(2) => Ok(()),
            Err(err) => Err(error(err)),
            Ok(stat) if !stat.is_file() => Err(EXISTS),
            Ok(_) if replace => Ok(()),
            Ok(_) => Err(CONFLICT),
        }
    }

    // A disk that ignores case has "Index.html" when its listing shows "index.html".
    pub(super) fn unlisted(&self, here: &Listing, name: &str) -> Result<Option<Entry>> {
        if here.entries.iter().any(|item| item.name == name) {
            return Ok(None);
        }
        let path = self.cwd.join(leaf(name)?);
        if self.destination(&path, false) != Err(CONFLICT) {
            return Ok(None);
        }
        let stat = self.channel.lstat(&path).map_err(error)?;
        Ok(Some(Entry {
            name: name.to_owned(),
            directory: false,
            size: stat.size.unwrap_or_default(),
            modified: stat.mtime.unwrap_or_default(),
            mode: None,
        }))
    }

    // Whether the folder shows exactly this name, whatever it is.
    fn has(&self, name: &str) -> Result<bool> {
        let items = self.channel.readdir(&self.cwd).map_err(error)?;
        Ok(items
            .iter()
            .any(|(path, _)| path.file_name().is_some_and(|item| item == name)))
    }

    pub(super) fn make_folder(&self, name: String) -> Result<()> {
        let path = self.cwd.join(leaf(&name)?);
        self.edit(Edit::Create { name }).or_else(|error| {
            let there = self.channel.lstat(&path).is_ok_and(|stat| stat.is_dir());
            if there {
                Ok(())
            } else {
                Err(error)
            }
        })
    }

    pub fn edit(&self, edit: Edit) -> Result<()> {
        match edit {
            Edit::Create { name } => self.channel.mkdir(&self.cwd.join(leaf(&name)?), 0o755),
            Edit::Rename { name, to } => {
                let source = self.cwd.join(leaf(&name)?);
                let destination = self.cwd.join(leaf(&to)?);
                let itself = other_case(&name, &to) && !self.has(&to)?;
                if !itself {
                    self.destination(&destination, false).map_err(taken)?;
                }
                let flags = Some(RenameFlags::empty());
                match self.channel.rename(&source, &destination, flags) {
                    // A server that never replaces finds the file itself under its new spelling, and refuses.
                    Err(err) if itself && matches!(err.code(), ErrorCode::SFTP(4 | 8 | 11)) => {
                        return replace::atomic(&self.session, &source, &destination, || Ok(()))
                            .map_err(|err| if err == NETWORK { err } else { REMOTE });
                    }
                    result => result,
                }
            }
            Edit::Delete { name, directory } => {
                let item = self.cwd.join(leaf(&name)?);
                if directory {
                    self.channel.rmdir(&item)
                } else {
                    self.channel.unlink(&item)
                }
            }
        }
        .map_err(error)
    }

    pub(super) fn transfer(
        &self,
        local: &Path,
        name: &str,
        replace: bool,
        flow: &mut Flow<'_>,
    ) -> Result<u64> {
        let remote = self.cwd.join(leaf(name)?);
        if !flow.job.upload {
            local_target(local, replace)?;
            let stat = self.channel.lstat(&remote).map_err(error)?;
            if !stat.is_file() {
                return Err(REMOTE);
            }
            let partial = Partial::open(
                flow,
                local,
                remote.to_string_lossy().into_owned(),
                stat.size,
                stat.mtime.map(|time| time.to_string()),
            )?;
            let mut data = self.channel.open(&remote).map_err(error)?;
            let partial = partial
                .receive(&mut data, flow)
                .map_err(|err| self.reason(err, REMOTE))?;
            data.close().map_err(error)?;
            let end = self.channel.lstat(&remote).map_err(error)?;
            if stat.size != end.size || stat.mtime != end.mtime {
                return Err(download::CHANGED);
            }
            return partial.finish(replace, flow);
        }
        if !local.symlink_metadata().map_err(|_| LOCAL)?.is_file() {
            return Err(LOCAL);
        }
        self.destination(&remote, replace)?;
        // A new file gets the default mode of the server: the replaced one keeps its own.
        let mode = match replace {
            true => self.channel.lstat(&remote).map_err(error)?.perm,
            false => None,
        };
        let source = File::open(local).map_err(|_| LOCAL)?;
        let expected = source.metadata().map_err(|_| LOCAL)?.len();
        let temporary = self
            .cwd
            .join(format!("ozden-{}.part", uuid::Uuid::new_v4()));
        let mut data = self
            .channel
            .open_mode(
                &temporary,
                OpenFlags::WRITE | OpenFlags::EXCLUSIVE,
                0o644,
                OpenType::File,
            )
            .map_err(error)?;
        let send = || -> Result<u64> {
            let sent = flow
                .copy(source, &mut data, 0, None)
                .map_err(|err| self.reason(err, STOPPED))?;
            data.close().map_err(error)?;
            if sent != expected {
                return Err("File size changed during transfer.");
            }
            self.destination(&remote, replace)?;
            let bits = |mode: Option<u32>| mode.map(|mode| mode & 0o7777);
            // WHY the look first: a server over an object store (AWS Transfer on S3) shows the same permissions for
            // every file and refuses every change of them, so no file could be replaced there.
            if mode.is_some()
                && bits(self.channel.lstat(&temporary).map_err(error)?.perm) != bits(mode)
            {
                let stat = FileStat {
                    size: None,
                    uid: None,
                    gid: None,
                    perm: bits(mode),
                    atime: None,
                    mtime: None,
                };
                self.channel
                    .setstat(&temporary, stat)
                    .map_err(|_| PERMISSIONS)?;
            }
            flow.check()?;
            let flags = if replace {
                RenameFlags::OVERWRITE
            } else {
                RenameFlags::empty()
            };
            match self.channel.rename(&temporary, &remote, Some(flags)) {
                Ok(()) => (),
                Err(err) if replace && matches!(err.code(), ErrorCode::SFTP(4 | 8 | 11)) => {
                    replace::atomic(&self.session, &temporary, &remote, || flow.check())?;
                }
                Err(err) => return Err(error(err)),
            }
            Ok(sent)
        };
        let result = send();
        drop(data);
        if result.is_err() {
            let _ = self.channel.unlink(&temporary);
        }
        result
    }
}

#[cfg(test)]
impl Ssh {
    pub(super) fn chmod(&self, name: &str, mode: u32) {
        let stat = FileStat {
            size: None,
            uid: None,
            gid: None,
            perm: Some(mode),
            atime: None,
            mtime: None,
        };
        self.channel.setstat(&self.cwd.join(name), stat).unwrap();
    }
}
