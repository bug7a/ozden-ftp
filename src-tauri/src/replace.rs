// Bismillah
//
// replace.rs — Ozden FTP v0.3.1
// Atomic replacement on SFTP v3 servers with the OpenSSH extension.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use super::*;
use ssh2::Channel;

pub(super) const UNAVAILABLE: &str =
    "This server could not replace the file safely. Retry with Save as.";
const EXTENSION: &[u8] = b"posix-rename@openssh.com";
const INIT_V3: [u8; 5] = [1, 0, 0, 0, 3];
const VERSION_V3: [u8; 5] = [2, 0, 0, 0, 3];
const EXTENDED_ID_1: [u8; 5] = [200, 0, 0, 0, 1];
const STATUS_ID_1: [u8; 5] = [101, 0, 0, 0, 1];

fn exchange(channel: &mut Channel, request: &[u8]) -> Result<Vec<u8>> {
    let size = u32::try_from(request.len()).map_err(|_| INVALID)?;
    channel
        .write_all(&size.to_be_bytes())
        .map_err(|_| NETWORK)?;
    channel.write_all(request).map_err(|_| NETWORK)?;
    let mut length = [0; 4];
    channel.read_exact(&mut length).map_err(|_| NETWORK)?;
    let count = u32::from_be_bytes(length) as usize;
    if !(5..=256 * 1024).contains(&count) {
        return Err(UNAVAILABLE);
    }
    let mut response = vec![0; count];
    channel.read_exact(&mut response).map_err(|_| NETWORK)?;
    Ok(response)
}

fn field<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (length, rest) = input.split_at_checked(4)?;
    let (value, tail) =
        rest.split_at_checked(u32::from_be_bytes(length.try_into().ok()?) as usize)?;
    *input = tail;
    Some(value)
}

fn supported(reply: &[u8]) -> bool {
    let Some(mut extensions) = reply.strip_prefix(&VERSION_V3) else {
        return false;
    };
    while let Some(name) = field(&mut extensions) {
        let Some(version) = field(&mut extensions) else {
            return false;
        };
        if name == EXTENSION && version == b"1" {
            return true;
        }
    }
    false
}

// ssh2's standard v3 rename cannot send the overwrite flag. Use a fresh
// subsystem on the same authenticated session so its packet IDs are isolated.
pub(super) fn atomic(
    session: &Session,
    from: &Path,
    to: &Path,
    check: impl Fn() -> Result<()>,
) -> Result<()> {
    let mut channel = session.channel_session().map_err(|_| UNAVAILABLE)?;
    channel.subsystem("sftp").map_err(|_| UNAVAILABLE)?;
    if !supported(&exchange(&mut channel, &INIT_V3)?) {
        return Err(UNAVAILABLE);
    }
    let mut request = EXTENDED_ID_1.to_vec();
    let from = from.to_str().ok_or(INVALID)?.replace('\\', "/");
    let to = to.to_str().ok_or(INVALID)?.replace('\\', "/");
    for value in [EXTENSION, from.as_bytes(), to.as_bytes()] {
        let length = u32::try_from(value.len()).map_err(|_| INVALID)?;
        request.extend_from_slice(&length.to_be_bytes());
        request.extend_from_slice(value);
    }
    check()?;
    let reply = exchange(&mut channel, &request)?;
    let _ = channel.close();
    match reply
        .strip_prefix(&STATUS_ID_1)
        .and_then(|data| data.get(..4))
    {
        Some([0, 0, 0, 0]) => Ok(()),
        Some([0, 0, 0, 6 | 7]) | None => Err(NETWORK),
        _ => Err(UNAVAILABLE),
    }
}
