// Changed for Ozden FTP (ssh2 0.9.7): mkpath() on Windows reads a name that is not UTF-8 instead of a panic.
// Everything else is the released crate. See the [patch.crates-io] note in the Cargo.toml of the project.
use std::borrow::Cow;
use std::path::{Path, PathBuf};

use {raw, Error, ErrorCode};

#[cfg(unix)]
pub fn path2bytes(p: &Path) -> Result<Cow<'_, [u8]>, Error> {
    use std::ffi::OsStr;
    use std::os::unix::prelude::*;
    let s: &OsStr = p.as_ref();
    check(Cow::Borrowed(s.as_bytes()))
}
#[cfg(windows)]
pub fn path2bytes(p: &Path) -> Result<Cow<'_, [u8]>, Error> {
    p.to_str()
        .map(|s| s.as_bytes())
        .ok_or_else(|| {
            Error::new(
                ErrorCode::Session(raw::LIBSSH2_ERROR_INVAL),
                "only unicode paths on windows may be used",
            )
        })
        .map(|bytes| {
            if bytes.contains(&b'\\') {
                // Normalize to Unix-style path separators
                let mut bytes = bytes.to_owned();
                for b in &mut bytes {
                    if *b == b'\\' {
                        *b = b'/';
                    }
                }
                Cow::Owned(bytes)
            } else {
                Cow::Borrowed(bytes)
            }
        })
        .and_then(check)
}

#[cfg(unix)]
pub fn mkpath(bytes: &[u8]) -> PathBuf {
    use std::ffi::OsStr;
    use std::os::unix::prelude::*;
    PathBuf::from(OsStr::from_bytes(bytes))
}
#[cfg(windows)]
pub fn mkpath(bytes: &[u8]) -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    if let Ok(name) = std::str::from_utf8(bytes) {
        return PathBuf::from(name);
    }
    // A byte of another encoding becomes half of a pair: to_str() of the path is None, as it is on Unix.
    let wide = |byte: &u8| match byte.is_ascii() {
        true => u16::from(*byte),
        false => 0xDC00 + u16::from(*byte),
    };
    PathBuf::from(OsString::from_wide(&bytes.iter().map(wide).collect::<Vec<_>>()))
}

fn check(b: Cow<[u8]>) -> Result<Cow<[u8]>, Error> {
    if b.iter().any(|b| *b == 0) {
        Err(Error::new(
            ErrorCode::Session(raw::LIBSSH2_ERROR_INVAL),
            "path provided contains a 0 byte",
        ))
    } else {
        Ok(b)
    }
}
