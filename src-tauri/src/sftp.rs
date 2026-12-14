// Bismillah
//
// sftp.rs — Ozden Transfer v0.3.1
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
use crate::sites::{Store, Target};
use base64::{engine::general_purpose::STANDARD_NO_PAD, Engine};
use ssh2::{ErrorCode, FileStat, HashType, OpenFlags, OpenType, RenameFlags, Session, Sftp};

pub struct Ssh {
    channel: Sftp,
    session: Session,
    cwd: PathBuf,
}

fn error(err: ssh2::Error) -> &'static str {
    match err.code() {
        ErrorCode::SFTP(6 | 7) | ErrorCode::Session(_) => NETWORK,
        _ => REMOTE,
    }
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
        let mut ssh = Session::new().map_err(|_| NETWORK)?;
        ssh.set_timeout(TIMEOUT.as_millis() as u32);
        ssh.set_tcp_stream(connect_socket(&target.host, target.port)?);
        ssh.handshake()
            .map_err(|_| "SSH handshake failed. Check the host and port.")?;
        let hash = ssh
            .host_key_hash(HashType::Sha256)
            .ok_or("No server fingerprint.")?;
        let fingerprint = format!("SHA256:{}", STANDARD_NO_PAD.encode(hash));
        // No password lookup or client key use until this exact host key is trusted.
        store.verify(target, &fingerprint, approval)?;
        let secret = store.password(id, target, password)?;
        if target.key.is_empty() {
            ssh.userauth_password(&target.user, &secret)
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
        let mut listing = Listing {
            path: cwd.to_str().ok_or(REMOTE)?.replace('\\', "/"),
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

    fn destination(&self, path: &Path, replace: bool) -> Result<()> {
        match self.channel.lstat(path) {
            Err(err) if err.code() == ErrorCode::SFTP(2) => Ok(()),
            Err(err) => Err(error(err)),
            Ok(stat) if !stat.is_file() => Err(EXISTS),
            Ok(_) if replace => Ok(()),
            Ok(_) => Err(CONFLICT),
        }
    }

    pub fn edit(&self, edit: Edit) -> Result<()> {
        match edit {
            Edit::Create { name } => self.channel.mkdir(&self.cwd.join(leaf(&name)?), 0o755),
            Edit::Rename { name, to } => {
                let destination = self.cwd.join(leaf(&to)?);
                self.destination(&destination, false).map_err(|err| {
                    if err == CONFLICT {
                        EXISTS
                    } else {
                        err
                    }
                })?;
                self.channel.rename(
                    &self.cwd.join(leaf(&name)?),
                    &destination,
                    Some(RenameFlags::empty()),
                )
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
            let partial = partial.receive(&mut data, flow)?;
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
            let sent = flow.copy(source, &mut data, 0, None)?;
            data.close().map_err(error)?;
            if sent != expected {
                return Err("File size changed during transfer.");
            }
            self.destination(&remote, replace)?;
            if let Some(mode) = mode {
                let stat = FileStat {
                    size: None,
                    uid: None,
                    gid: None,
                    perm: Some(mode & 0o7777),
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
                    replace::atomic(&self.session, &temporary, &remote, flow)?;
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
