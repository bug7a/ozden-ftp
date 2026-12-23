// Bismillah
//
// checks.rs — Ozden FTP v0.3.4
// Local checks and an opt-in loopback round trip.
//
// Started Date: December 2026
// Webpage: https://bug7a.github.io/
//
// Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
// Licensed under the Apache License, Version 2.0
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn local_files() {
    let root = tempfile::tempdir().unwrap();
    for bad in ["", "..", ".", "a/b", "a\\b", "x\r\n", "C:test", "/tmp"] {
        assert!(leaf(bad).is_err());
    }
    let path = root.path();
    edit_local(path, Edit::Create { name: "one".into() }).unwrap();
    edit_local(
        path,
        Edit::Rename {
            name: "one".into(),
            to: "two".into(),
        },
    )
    .unwrap();
    let child = open_local(path, "two").unwrap();
    fs::write(path.join("two/file"), b"keep").unwrap();
    assert!(edit_local(
        path,
        Edit::Delete {
            name: "two".into(),
            directory: true
        }
    )
    .is_err());
    assert_eq!(
        open_local(&local_path(&child), "..").unwrap().entries.len(),
        1
    );
    // Only the case changes: allowed on a disk that ignores case, another name still is not.
    fs::write(path.join("index.html"), b"page").unwrap();
    fs::write(path.join("other.html"), b"other").unwrap();
    let rename = |name: &str, to: &str| {
        edit_local(
            path,
            Edit::Rename {
                name: name.into(),
                to: to.into(),
            },
        )
    };
    rename("index.html", "Index.html").unwrap();
    assert!(local(path)
        .unwrap()
        .entries
        .iter()
        .any(|entry| entry.name == "Index.html"));
    assert_eq!(rename("Index.html", "other.html"), Err(EXISTS));
    // A name the disk can not have is not a name that is taken.
    assert_eq!(rename("Index.html", &"x".repeat(300)), Err(INVALID));
    #[cfg(windows)]
    assert_eq!(rename("Index.html", "what?.html"), Err(INVALID));
}

#[test]
fn device_names() {
    for name in ["CON", "nul.js", "COM1", "com1.txt", "LPT9", "lpt².log"] {
        assert!(device_name(name), "{name}");
    }
    for name in ["comp", "comp.js", "comb.png", "Come.html", "com", "com10"] {
        assert!(!device_name(name), "{name}");
    }
}

#[test]
fn server_names() {
    let listing = |names: &[&str]| Listing {
        entries: names
            .iter()
            .map(|name| Entry {
                name: name.to_string(),
                directory: false,
                size: 0,
                modified: 0,
                mode: None,
            })
            .collect(),
        ..Default::default()
    };
    let (one, two) = ("ürün.txt", "u\u{308}ru\u{308}n.txt");
    for (here, name, expected) in [
        (&[][..], two, one),
        (&[one], two, one),
        (&[two], two, two),
        (&[two], one, two),
        (&[two, one], two, one),
        (&["index.html"], "Index.html", "Index.html"),
    ] {
        assert_eq!(batch::server_name(&listing(here), name), expected);
    }
}

#[test]
fn verbatim_paths() {
    let plain = |text: &str| without_verbatim(PathBuf::from(text));
    assert_eq!(plain(r"\\?\C:\Users\demo"), PathBuf::from(r"C:\Users\demo"));
    assert_eq!(
        plain(r"\\?\UNC\server\share"),
        PathBuf::from(r"\\?\UNC\server\share")
    );
    assert_eq!(plain("/Users/demo"), PathBuf::from("/Users/demo"));
}

#[test]
fn listing_lines() {
    let lines = |text: &[&str]| text.iter().map(|line| line.to_string()).collect();
    let list = read_lines(
        "/".into(),
        lines(&[
            "total 24",
            "-rw-------    1 user  staff   12 Dec 13 17:21 config.php",
            "-rwsr-x--T    1 user  staff   12 Dec 13 17:21 tool.sh",
            "lrwxrwxrwx    1 user  staff   11 Dec 13 17:21 www -> public_html",
            "drwxr-xr-x    2 user  staff   64 Dec 13 17:21 public_html",
        ]),
        false,
    );
    let names: Vec<_> = list
        .entries
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names, ["config.php", "tool.sh", "public_html"]);
    assert_eq!(list.entries[0].mode, Some(0o600));
    assert_eq!(list.entries[1].mode, Some(0o5750));
    assert_eq!(
        (list.skipped, list.links.as_slice()),
        (0, &["www".to_string()][..])
    );
    let machine = read_lines(
        "/".into(),
        lines(&[
            "type=file;size=12;modify=20261213172100;UNIX.mode=0755; tool.sh",
            "type=OS.unix=slink:/home/site/public_html;modify=20261213172100; www",
            "type=file;size=3;modify=20261213172100; plain.txt",
            "type=cdir;modify=20261213172100; /home/site",
            "Type=pdir;modify=20261213172100; /home",
        ]),
        true,
    );
    assert_eq!(machine.entries[0].mode, Some(0o755));
    assert_eq!(machine.entries[1].mode, None);
    assert_eq!(
        (machine.skipped, machine.links.as_slice()),
        (0, &["www".to_string()][..])
    );
    // Both are left out, but only the second one can hide a name.
    let unclear = read_lines(
        "/".into(),
        lines(&[
            "type=file;size=3;modify=20261213172100; backup 12:30.zip",
            "type=OS.unix=socket;modify=20261213172100; lost.txt",
        ]),
        true,
    );
    assert_eq!((unclear.skipped, unclear.unread.len()), (2, 1));
}

#[test]
#[ignore = "OZDEN_TEST_FOLDER: a folder on an exFAT disk (hdiutil create -fs ExFAT)"]
fn exfat_download() {
    let folder = PathBuf::from(std::env::var("OZDEN_TEST_FOLDER").unwrap());
    let path = folder.join(format!("ozden-check-{}.bin", uuid::Uuid::new_v4()));
    let job = task("test", false);
    let mut flow = Flow {
        job: &job,
        stop: &Stop::default(),
        progress: &mut |_, _| {},
        saved: &mut None,
        server: "loopback",
    };
    let partial = Partial::open(&mut flow, &path, "/source".into(), None, None).unwrap();
    let received = partial.receive(&b"whole"[..], &mut flow).unwrap();
    let result = received.finish(false, &flow);
    let content = fs::read(&path);
    let _ = fs::remove_file(&path);
    assert_eq!(result, Ok(5));
    assert_eq!(content.unwrap(), b"whole");
}

#[test]
#[ignore = "checks/server.py supplies the ephemeral loopback server"]
fn round_trip() {
    let port = std::env::var("OZDEN_TEST_PORT").unwrap().parse().unwrap();
    let certificate = std::env::var("OZDEN_TEST_CERT").ok();
    let login = || Login {
        host: "localhost".into(),
        port,
        user: "test".into(),
        password: "loopback".into(),
        tls: certificate.is_some(),
    };
    let mut roots = vec![];
    if let Some(path) = &certificate {
        use rustls::pki_types::pem::PemObject;
        assert!(
            login().open().is_err(),
            "untrusted certificate was accepted"
        );
        roots.push(CertificateDer::from_pem_file(path).unwrap());
    }
    let client = login().connect(roots).unwrap();
    let mut remote = crate::Remote::Ftp(Box::new(client));
    check_dates(&mut remote);
    exercise(&mut remote);
    other_case(&mut remote, "/anycase");
    closed_port(&mut remote);
    unclear_names(&mut remote);
    abrupt_end(&mut remote, certificate.is_some());
    strict_names(&mut remote);
    hidden_names(&mut remote);
    if certificate.is_none() {
        links_and_quota(&mut remote);
    }
}

// The server answers in its folder "closed" with a data port nobody listens on.
fn closed_port(remote: &mut Remote) {
    let original = remote.browse("").unwrap().path;
    let Remote::Ftp(client) = remote else {
        unreachable!()
    };
    let name = "closed".to_owned();
    edit_remote(client, Edit::Create { name }).unwrap();
    assert_eq!(
        remote.browse("closed").err(),
        Some("Data connection failed. Check passive FTP support.")
    );
    assert_eq!(remote.browse(&original).unwrap().path, original);
}

// The folder "mixed" shows a name that is not UTF-8 and a line nobody can read, "lost.txt".
fn unclear_names(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    let listing = remote.browse("mixed").unwrap();
    assert_eq!((listing.entries.len(), listing.skipped), (0, 2));
    for name in ["new.txt", "lost.txt"] {
        fs::write(local.join(name), b"new").unwrap();
    }
    run(remote, local, &task("new.txt", true)).unwrap();
    assert!(matches!(
        run(remote, local, &task("new.txt", true)),
        Ok(Outcome::Conflict { .. })
    ));
    const UNCLEAR: &str = "Cannot verify the destination. The listing is incomplete.";
    assert_eq!(
        run(remote, local, &task("lost.txt", true)).err(),
        Some(UNCLEAR)
    );
    let Remote::Ftp(client) = remote else {
        unreachable!()
    };
    let mut rename = |to: &str| {
        let name = "new.txt".to_owned();
        edit_remote(
            client,
            Edit::Rename {
                name,
                to: to.into(),
            },
        )
    };
    assert_eq!(rename("lost.txt"), Err(UNCLEAR));
    rename("other.txt").unwrap();
    assert_eq!(remote.browse("").unwrap().entries[0].name, "other.txt");
    remote.browse(&original).unwrap();
}

// Over TLS the data connections of the folder "abrupt" end without close_notify. A file is whole when its size
// says so; "nosize.bin" has none, so nobody can tell.
fn abrupt_end(remote: &mut Remote, secure: bool) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    assert_eq!(remote.browse("abrupt").unwrap().entries.len(), 2);
    run(remote, local, &task("source.bin", false)).unwrap();
    assert_eq!(fs::read(local.join("source.bin")).unwrap().len(), 262_144);
    let unsure = run(remote, local, &task("nosize.bin", false));
    assert_eq!(unsure.err(), secure.then_some(NETWORK));
    assert_eq!(local.join("nosize.bin").exists(), !secure);
    fs::write(local.join("up.bin"), b"up").unwrap();
    run(remote, local, &task("up.bin", true)).unwrap();
    assert_eq!(remote.browse(&original).unwrap().path, original);
}

// The folder "strict" refuses a rename onto a name that is taken (IIS). Nothing new can get the name "locked.txt"
// there: the old file has to come back. For "stuck.txt" that is refused too, and the person reads where the old file is.
fn strict_names(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    remote.browse("strict").unwrap();
    for (name, expected) in [
        ("page.html", None),
        ("locked.txt", Some(REMOTE)),
        ("stuck.txt", Some(OLD_FILE)),
    ] {
        fs::write(local.join(name), b"new").unwrap();
        let mut job = task(name, true);
        assert!(matches!(
            run(remote, local, &job),
            Ok(Outcome::Conflict { .. })
        ));
        job.policy = Policy::Replace;
        assert_eq!(run(remote, local, &job).err(), expected, "{name}");
    }
    let mut names: Vec<_> = remote.browse("").unwrap().entries;
    names.sort_by(|a, b| a.name.cmp(&b.name));
    let names: Vec<_> = names.iter().map(|entry| entry.name.as_str()).collect();
    let ["locked.txt", old, "page.html"] = names[..] else {
        panic!("{names:?}");
    };
    assert!(old.starts_with("ozden-") && old.ends_with(".old"));
    let (Remote::Ftp(client), name) = (&mut *remote, old.to_owned()) else {
        unreachable!()
    };
    let directory = false;
    edit_remote(client, Edit::Delete { name, directory }).unwrap();
    remote.browse(&original).unwrap();
}

// The folder "hidden" does not show the names that begin with a dot (the default of vsftpd).
fn hidden_names(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    let folder = remote.browse("hidden").unwrap();
    assert!(folder.entries.is_empty());
    fs::create_dir(local.join(".well-known")).unwrap();
    for name in [
        ".htaccess",
        ".user.ini",
        ".link",
        ".new",
        ".well-known/new.txt",
    ] {
        fs::write(local.join(name), b"new").unwrap();
    }
    let mut file = task(".htaccess", true);
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Conflict { destination, .. }) if destination > 0
    ));
    file.policy = Policy::Skip;
    assert!(matches!(run(remote, local, &file), Ok(Outcome::Skipped)));
    file.policy = Policy::Replace;
    run(remote, local, &file).unwrap();
    file.name = ".user.ini".into();
    run(remote, local, &file).unwrap();
    assert_eq!(run(remote, local, &task(".link", true)).err(), Some(EXISTS));
    assert!(matches!(
        run(remote, local, &task(".new", true)),
        Ok(Outcome::Done { .. })
    ));
    let mut known = task(".well-known", true);
    known.directory = true;
    assert!(matches!(
        run(remote, local, &known),
        Ok(Outcome::Folder { .. })
    ));
    assert_eq!(remote.browse("").unwrap().path, folder.path);
    let mut nested = task("new.txt", true);
    nested.parents = vec![".well-known".into()];
    run(remote, local, &nested).unwrap();
    remote.browse(&original).unwrap();
}

// The plain server lists with LIST, so a link is an "l" line; its folder "full" runs out of space.
fn links_and_quota(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    fs::write(local.join("www"), b"file").unwrap();
    assert!(matches!(
        run(remote, local, &task("www", true)),
        Err(EXISTS)
    ));
    let Remote::Ftp(client) = remote else {
        unreachable!()
    };
    edit_remote(
        client,
        Edit::Create {
            name: "full".into(),
        },
    )
    .unwrap();
    fs::create_dir(local.join("full")).unwrap();
    fs::write(local.join("full/big.bin"), vec![1u8; 600_001]).unwrap();
    let mut big = task("big.bin", true);
    big.parents = vec!["full".into()];
    assert!(matches!(run(remote, local, &big), Err(SPACE)));
    assert_eq!(remote.browse("").unwrap().path, original);
}

#[test]
#[ignore = "checks/sftp.py supplies the ephemeral loopback server"]
fn ssh_transfer() {
    use super::sftp::Ssh;
    use crate::sites::{Protocol, Store, Target};
    let root = tempfile::tempdir().unwrap();
    let store = Store::new(root.path().into());
    let mut target = Target {
        host: "127.0.0.1".into(),
        port: std::env::var("OZDEN_TEST_PORT").unwrap().parse().unwrap(),
        protocol: Protocol::Sftp,
        key: String::new(),
        user: "test".into(),
    };
    let hash = std::env::var("OZDEN_TEST_HASH").unwrap();
    let first = Ssh::open(&store, &target, None, "loopback".into(), None);
    let question = format!("VERIFY {hash}");
    assert_eq!(first.err().unwrap(), question);
    let server = Ssh::open(&store, &target, None, "loopback".into(), Some(&question)).unwrap();
    let mut server = crate::Remote::Sftp(server);
    if let crate::Remote::Sftp(s) = &server {
        s.edit(Edit::Create {
            name: "transfer".into(),
        })
        .unwrap();
    }
    server.browse("transfer").unwrap();
    let name = "örnek.bin";
    let bytes = vec![9u8; 262_144];
    let source = root.path();
    let destination = source.join("download");
    fs::create_dir(&destination).unwrap();
    fs::write(source.join(name), &bytes).unwrap();
    let job = task(name, true);
    assert!(matches!(
        run(&mut server, source, &job),
        Ok(Outcome::Done { .. })
    ));
    assert!(matches!(
        run(&mut server, source, &job),
        Ok(Outcome::Conflict { .. })
    ));
    drop(server);
    target.key = std::env::var("OZDEN_TEST_KEY").unwrap();
    let mut server = Ssh::open(&store, &target, None, "test-phrase".into(), None).unwrap();
    assert_eq!(server.browse("/transfer").unwrap().entries[0].name, name);
    let mut connected = crate::Remote::Sftp(server);
    run(&mut connected, &destination, &task(name, false)).unwrap();
    let crate::Remote::Sftp(mut server) = connected else {
        unreachable!()
    };
    assert_eq!(fs::read(destination.join(name)).unwrap(), bytes);
    server
        .edit(Edit::Rename {
            name: name.into(),
            to: "done.bin".into(),
        })
        .unwrap();
    server
        .edit(Edit::Delete {
            name: "done.bin".into(),
            directory: false,
        })
        .unwrap();
    server.browse("..").unwrap();
    server
        .edit(Edit::Delete {
            name: "transfer".into(),
            directory: true,
        })
        .unwrap();
    let mut remote = crate::Remote::Sftp(server);
    exercise(&mut remote);
    refused_copies(&mut remote, || {
        Remote::Sftp(Ssh::open(&store, &target, None, "test-phrase".into(), None).unwrap())
    });
    // This account has no "password" method: the server asks for the password as a question.
    let asked = Target {
        user: "asks".into(),
        key: String::new(),
        ..target.clone()
    };
    let open = |password: &str| Ssh::open(&store, &asked, None, password.into(), None);
    open("loopback").unwrap().browse("").unwrap();
    assert_eq!(
        open("wrong").err().unwrap(),
        "Login failed. Check the username and password."
    );
    fixed_modes(&mut remote);
    deep_files(&mut remote);
    other_case(&mut remote, "/");
    target.key = String::new();
    known_keys(&target, &hash);
}

// The folder "fixed" refuses every change of the permissions, as a server over an object store does.
fn fixed_modes(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    remote.browse("/").unwrap();
    let copy = |name: &str, policy: Policy| {
        let mut job = task(name, true);
        job.parents = vec!["fixed".into()];
        job.policy = policy;
        job
    };
    fs::create_dir(root.path().join("fixed")).unwrap();
    for name in ["page.html", "private.txt"] {
        fs::write(root.path().join("fixed").join(name), b"new").unwrap();
    }
    run(remote, root.path(), &copy("page.html", Policy::Replace)).unwrap();
    assert_eq!(
        run(remote, root.path(), &copy("private.txt", Policy::Replace)).err(),
        Some(PERMISSIONS)
    );
}

// The disk of a server on Windows finds "Page.html" as "page.html" too, but its listing has only the first name.
fn other_case(remote: &mut Remote, place: &str) {
    if !cfg!(windows) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    remote.browse(place).unwrap();
    fs::create_dir(local.join("Case")).unwrap();
    fs::write(local.join("Case/inside.txt"), b"inside").unwrap();
    fs::write(local.join("Page.html"), b"first").unwrap();
    let mut folder = task("Case", true);
    folder.directory = true;
    run(remote, local, &folder).unwrap();
    run(remote, local, &task("Page.html", true)).unwrap();
    folder.name = "case".into();
    run(remote, local, &folder).unwrap();
    let mut inside = task("inside.txt", true);
    inside.parents = vec!["case".into()];
    run(remote, local, &inside).unwrap();
    assert_eq!(remote.browse("Case").unwrap().entries.len(), 1);
    remote.browse(place).unwrap();
    let mut file = task("page.html", true);
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Conflict { destination, .. }) if destination > 0
    ));
    file.policy = Policy::Replace;
    run(remote, local, &file).unwrap();
    // The letters of a name can change. The name of another file is still taken, in any letters.
    let names = remote.browse("").unwrap().entries;
    let page = names.iter().find(|entry| !entry.directory).unwrap();
    let mut rename = |name: &str, to: &str| {
        let edit = Edit::Rename {
            name: name.into(),
            to: to.into(),
        };
        match remote {
            Remote::Ftp(client) => edit_remote(client, edit)?,
            Remote::Sftp(client) => client.edit(edit)?,
        }
        let names = remote.browse("").unwrap().entries;
        Ok(names.iter().any(|entry| entry.name == to))
    };
    assert_eq!(rename(&page.name, "PAGE.html"), Ok(true));
    assert_eq!(rename("Case", "CASE"), Ok(true));
    assert_eq!(rename("CASE", "PAGE.html"), Err(EXISTS));
    assert_eq!(rename("CASE", "page.html"), Err(EXISTS));
    remote.browse("/").unwrap();
}

// Files deep in a folder. checks/sftp.py looks which folders were listed for them.
fn deep_files(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    remote.browse("/").unwrap();
    fs::create_dir_all(local.join("deep/one/two")).unwrap();
    fs::write(local.join("deep/one/two/new.txt"), b"new").unwrap();
    let mut file = task("new.txt", true);
    file.parents = ["deep", "one", "two"].map(String::from).to_vec();
    run(remote, local, &file).unwrap();
    file.upload = false;
    file.policy = Policy::Replace;
    run(remote, local, &file).unwrap();
    assert_eq!(remote.browse("").unwrap().path, "/");
}

// The server has an RSA, an ECDSA and an Ed25519 key, and shows the last one unless another type is asked for.
fn known_keys(target: &crate::sites::Target, best: &str) {
    use super::sftp::Ssh;
    let root = tempfile::tempdir().unwrap();
    let store = crate::sites::Store::new(root.path().into());
    let file = root.path().join("sites.json");
    let open =
        |approval: Option<&str>| Ssh::open(&store, target, None, "loopback".into(), approval).err();
    let trust = |fingerprint: &str| {
        let host = format!("[{}]:{}", target.host, target.port);
        let list = serde_json::json!({ "sites": [], "hosts": { host: fingerprint } });
        fs::write(&file, list.to_string()).unwrap();
    };
    // A list of an older version: the key it trusts is found, its type is noted, then it is asked for at once.
    for (name, kind) in [
        ("OZDEN_TEST_RSA", "ssh-rsa"),
        ("OZDEN_TEST_ECDSA", "ecdsa-sha2-nistp256"),
    ] {
        trust(&std::env::var(name).unwrap());
        assert_eq!(open(None), None, "{name}");
        assert!(fs::read_to_string(&file).unwrap().contains(kind), "{name}");
        assert_eq!(open(None), None, "{name}, its type is known");
    }
    // Another server behind the same name: nothing is sent to it before a yes to these two keys.
    trust("SHA256:old");
    let question = format!("CHANGED SHA256:old {best}");
    assert_eq!(open(None).as_deref(), Some(question.as_str()));
    let new_server = format!("VERIFY {best}");
    assert_eq!(open(Some(&new_server)).as_deref(), Some(question.as_str()));
    assert_eq!(open(Some(&question)), None);
    assert_eq!(open(None), None);
}

// The server refuses the data in its folder "full" and drops the connection in "cut".
fn refused_copies(remote: &mut Remote, login: impl Fn() -> Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    for folder in ["full", "cut"] {
        fs::create_dir(local.join(folder)).unwrap();
        fs::write(local.join(folder).join("big.bin"), vec![1u8; 600_001]).unwrap();
    }
    let copy = |folder: &str, name: &str, upload: bool| {
        let mut job = task(name, upload);
        job.parents = vec![folder.into()];
        job
    };
    assert_eq!(
        run(remote, local, &copy("full", "big.bin", true)).err(),
        Some("The server stopped writing the file. Check its free space and quota.")
    );
    assert_eq!(
        run(remote, local, &copy("full", "source.bin", false)).err(),
        Some(REMOTE)
    );
    assert_eq!(remote.browse("full").unwrap().entries.len(), 1);
    for (name, upload) in [("big.bin", true), ("source.bin", false)] {
        let mut remote = login();
        assert_eq!(
            run(&mut remote, local, &copy("cut", name, upload)).err(),
            Some(NETWORK)
        );
    }
}

use crate::Remote;
use batch::{Job, Outcome, Policy, Stop};

fn task(name: &str, upload: bool) -> Job {
    Job {
        id: 7,
        parents: vec![],
        name: name.into(),
        save_as: None,
        upload,
        directory: false,
        policy: Policy::Ask,
        external: None,
    }
}

fn run(remote: &mut Remote, local: &Path, job: &Job) -> Result<Outcome> {
    let mut count = 0;
    let result = job.run(
        local,
        remote,
        &mut Flow {
            job,
            stop: &Stop::default(),
            progress: &mut |done, _| count = done,
            saved: &mut None,
            server: "loopback",
        },
    );
    if let Ok(Outcome::Done { bytes }) = &result {
        assert_eq!(count, *bytes);
    }
    result
}

fn check_dates(remote: &mut Remote) {
    let dir = tempfile::tempdir().unwrap();
    let local = dir.path();
    let stamp: u64 = std::env::var("OZDEN_TEST_STAMP").unwrap().parse().unwrap();
    let set_time = |name: &str, seconds: u64| {
        let path = local.join(name);
        fs::write(&path, b"latest local").unwrap();
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds))
            .unwrap();
    };
    fs::write(local.join("fresh.txt"), b"new").unwrap();
    let fresh = run(remote, local, &task("fresh.txt", true));
    assert!(
        matches!(fresh, Ok(Outcome::Done { bytes: 3 })),
        "{:?}",
        fresh.err()
    );
    let name = "timeline.txt";
    let mut job = task(name, true);
    set_time(name, stamp - 45);
    assert!(
        matches!(run(remote,local,&job),Ok(Outcome::Conflict{destination,..}) if destination==stamp)
    );
    job.policy = Policy::Newer;
    for t in [stamp - 45, stamp] {
        set_time(name, t);
        assert!(matches!(run(remote, local, &job), Ok(Outcome::Skipped)));
    }
    job.upload = false;
    for t in [stamp, stamp + 1] {
        set_time(name, t);
        assert!(matches!(run(remote, local, &job), Ok(Outcome::Skipped)));
    }
    set_time(name, stamp - 45);
    assert!(matches!(run(remote, local, &job), Ok(Outcome::Done { .. })));
    assert_eq!(fs::read(local.join(name)).unwrap(), b"newer remote");
    set_time(name, stamp + 1);
    job.upload = true;
    let got = run(remote, local, &job);
    assert!(matches!(got, Ok(Outcome::Done { .. })), "{:?}", got.err());
    for upload in [true, false] {
        let mut missing = task("unknown.txt", upload);
        set_time(&missing.name, stamp + 1);
        assert!(matches!(
            run(remote, local, &missing),
            Ok(Outcome::Conflict { source: 0, .. } | Outcome::Conflict { destination: 0, .. })
        ));
        missing.policy = Policy::Newer;
        assert!(matches!(
            run(remote, local, &missing),
            Err("Cannot compare modification dates.")
        ));
        assert_eq!(
            fs::read(local.join(&missing.name)).unwrap(),
            b"latest local"
        );
    }
}

fn exercise(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let name = "Örnek dosya.bin";
    let bytes: Vec<u8> = (0..=255).cycle().take(600_001).collect();
    let original = remote.browse("").unwrap().path;
    fs::create_dir_all(local.join("site/empty")).unwrap();
    fs::write(local.join("site").join(name), &bytes).unwrap();
    let mut folder = task("site", true);
    folder.directory = true;
    assert!(
        matches!(run(remote,local,&folder),Ok(Outcome::Folder{children,..}) if children.len()==2)
    );
    let mut empty = task("empty", true);
    empty.parents.push("site".into());
    empty.directory = true;
    run(remote, local, &empty).unwrap();
    let mut file = task(name, true);
    file.parents = empty.parents.clone();
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Done { bytes: 600_001 })
    ));
    assert!(matches!(
        run(remote, local, &file),
        Ok(Outcome::Conflict { .. })
    ));
    file.policy = Policy::Skip;
    assert!(matches!(run(remote, local, &file), Ok(Outcome::Skipped)));
    file.policy = Policy::Replace;
    let stop = Stop::default();
    let cancel = file.run(
        local,
        remote,
        &mut Flow {
            job: &file,
            stop: &stop,
            progress: &mut |_, _| stop.cancel(file.id),
            saved: &mut None,
            server: "loopback",
        },
    );
    assert!(matches!(cancel, Err(CANCELED)));
    assert_eq!(remote.browse("").unwrap().path, original);
    let download = local.join("download");
    fs::create_dir(&download).unwrap();
    folder.upload = false;
    empty.upload = false;
    file.upload = false;
    file.policy = Policy::Ask;
    assert!(
        matches!(run(remote,&download,&folder),Ok(Outcome::Folder{children,..}) if children.len()==2)
    );
    run(remote, &download, &empty).unwrap();
    assert!(download.join("site/empty").is_dir());
    // Seed a truncated stream, then fetch the rest over the actual protocol.
    let target = download.join("site").join(name);
    let listing = remote.browse("site").unwrap();
    let stamp = match remote {
        Remote::Ftp(client) => client.mdtm(name).unwrap().to_string(),
        Remote::Sftp(_) => listing
            .entries
            .iter()
            .find(|e| e.name == name)
            .unwrap()
            .modified
            .to_string(),
    };
    // The app keeps the place of an SFTP file as a path of this computer: "/site\\name" on Windows.
    let place = match remote {
        Remote::Ftp(_) => format!("{}/{name}", listing.path),
        Remote::Sftp(_) => Path::new(&listing.path)
            .join(name)
            .to_string_lossy()
            .into_owned(),
    };
    remote.browse(&original).unwrap();
    // Preserve an existing destination when the prefix differs, even if
    // timestamps and the final 64 KiB of the partial copy match.
    file.policy = Policy::Replace;
    fs::write(&target, b"keep").unwrap();
    for changed in [true, false] {
        let mut saved = None;
        let mut resumed = 0;
        let mut flow = Flow {
            job: &file,
            stop: &Stop::default(),
            server: "loopback",
            saved: &mut saved,
            progress: &mut |_, offset| resumed = offset,
        };
        let partial = Partial::open(
            &mut flow,
            &target,
            place.clone(),
            Some(bytes.len() as u64),
            Some(stamp.clone()),
        )
        .unwrap();
        let mut prefix = bytes[..200_000].to_vec();
        if changed {
            prefix[0] = 255;
        }
        assert!(matches!(
            partial.receive(&prefix[..], &mut flow),
            Err(NETWORK)
        ));
        let result = file.run(&download, remote, &mut flow);
        if changed {
            assert!(matches!(result, Err(download::CHANGED)));
            assert_eq!(fs::read(&target).unwrap(), b"keep");
        } else {
            assert!(matches!(result, Ok(Outcome::Done { bytes: 600_001 })));
            assert_eq!(resumed, 200_000);
        }
    }
    // Cancel at EOF and then immediately after validating a partial transfer.
    assert_eq!(fs::read(&target).unwrap(), bytes);
    fs::write(&target, b"keep").unwrap();
    for partial_size in [0, 200_000] {
        let stop = Stop::default();
        let mut flow = Flow {
            job: &file,
            stop: &stop,
            server: "loopback",
            saved: &mut None,
            progress: &mut |done, offset| {
                if done == bytes.len() as u64 || offset > 0 {
                    stop.cancel(file.id);
                }
            },
        };
        if partial_size > 0 {
            let partial = Partial::open(
                &mut flow,
                &target,
                format!("{}/{name}", listing.path),
                Some(bytes.len() as u64),
                Some(stamp.clone()),
            )
            .unwrap();
            assert!(matches!(
                partial.receive(&bytes[..partial_size], &mut flow),
                Err(NETWORK)
            ));
        }
        assert!(matches!(
            file.run(&download, remote, &mut flow),
            Err(CANCELED)
        ));
        assert_eq!(remote.browse("").unwrap().path, original);
        assert_eq!(fs::read(&target).unwrap(), b"keep");
    }
    run(remote, &download, &file).unwrap();
    file.policy = Policy::Ask;
    assert_eq!(fs::read(&target).unwrap(), bytes);
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Conflict { .. })
    ));
    file.save_as = Some("other.bin".into());
    run(remote, &download, &file).unwrap();
    assert_eq!(fs::read(download.join("site/other.bin")).unwrap(), bytes);
    // A download has the mode of a new file of this account, not the 600 of a temporary file.
    #[cfg(unix)]
    {
        fs::write(download.join("probe"), b"").unwrap();
        assert_eq!(
            mode(&download.join("site/other.bin")),
            mode(&download.join("probe"))
        );
    }
    file.save_as = None;
    fs::write(&target, b"old").unwrap();
    file.policy = Policy::Newer;
    // Closed again at once: Windows does not replace an open file.
    let set_time = |time: SystemTime| {
        let output = File::options().write(true).open(&target).unwrap();
        output.set_modified(time).unwrap();
    };
    set_time(SystemTime::UNIX_EPOCH + Duration::from_secs(60));
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Done { .. })
    ));
    set_time(SystemTime::now() + Duration::from_secs(86400));
    assert!(matches!(
        run(remote, &download, &file),
        Ok(Outcome::Skipped)
    ));
    assert_eq!(fs::read(&target).unwrap(), bytes);
    let old = fs::read(&target).unwrap();
    file.name = "missing.bin".into();
    file.save_as = Some(name.into());
    file.policy = Policy::Replace;
    assert!(run(remote, &download, &file).is_err());
    assert_eq!(fs::read(&target).unwrap(), old);
    file.name = name.into();
    file.save_as = None;
    file.upload = true;
    fs::write(local.join("site").join(name), b"changed").unwrap();
    // A replaced file keeps its permissions on the server and on this computer.
    set_mode(remote, name, 0o600);
    run(remote, local, &file).unwrap();
    assert_eq!(remote_mode(remote, name), Some(0o600));
    file.upload = false;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
    }
    run(remote, &download, &file).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"changed");
    #[cfg(unix)]
    assert_eq!(mode(&target), 0o755);
    if matches!(remote, Remote::Sftp(_)) {
        let mut keep = task("keep.bin", true);
        keep.parents = file.parents.clone();
        let path = local.join("site/keep.bin");
        fs::write(&path, b"original").unwrap();
        run(remote, local, &keep).unwrap();
        fs::write(&path, b"refused").unwrap();
        keep.policy = Policy::Replace;
        assert!(matches!(
            run(remote, local, &keep),
            Err("This server could not replace the file safely. Retry with Save as.")
        ));
    }
    file.parents = vec!["..".into()];
    assert!(run(remote, &download, &file).is_err());
    assert_eq!(remote.browse("").unwrap().path, original);
    composed_names(remote);
}

// A Mac writes "ü" as two letters. The server gets one, and a name it has already keeps its own spelling.
fn composed_names(remote: &mut Remote) {
    let root = tempfile::tempdir().unwrap();
    let local = root.path();
    let original = remote.browse("").unwrap().path;
    let names = |remote: &mut Remote, folder: &str| -> Vec<String> {
        let list = remote.browse(folder).unwrap();
        remote.browse(&original).unwrap();
        list.entries.into_iter().map(|entry| entry.name).collect()
    };
    let (folder, file) = ("Go\u{308}rsel", "u\u{308}ru\u{308}n.txt");
    let mut make = task(folder, true);
    make.directory = true;
    let mut copy = task(file, true);
    copy.parents = vec![folder.into()];
    fs::create_dir(local.join(folder)).unwrap();
    fs::write(local.join(folder).join(file), b"new").unwrap();
    run(remote, local, &make).unwrap();
    run(remote, local, &make).unwrap();
    assert!(matches!(
        run(remote, local, &copy),
        Ok(Outcome::Done { .. })
    ));
    assert!(matches!(
        run(remote, local, &copy),
        Ok(Outcome::Conflict { .. })
    ));
    assert_eq!(names(remote, "Görsel"), ["ürün.txt"]);

    let (here, there) = ("Ölçü", "O\u{308}lc\u{327}u\u{308}");
    let create = Edit::Create { name: there.into() };
    match remote {
        Remote::Ftp(client) => edit_remote(client, create).unwrap(),
        Remote::Sftp(client) => client.edit(create).unwrap(),
    }
    fs::create_dir(local.join(here)).unwrap();
    fs::write(local.join(here).join(file), b"new").unwrap();
    copy.parents = vec![here.into()];
    make.name = here.into();
    run(remote, local, &make).unwrap();
    run(remote, local, &copy).unwrap();
    assert_eq!(names(remote, there), ["ürün.txt"]);
    assert!(!names(remote, "").iter().any(|name| name == here));
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

fn set_mode(remote: &mut Remote, name: &str, mode: u32) {
    remote.browse("site").unwrap();
    match remote {
        Remote::Ftp(client) => {
            client.site(format!("CHMOD {mode:o} {name}")).unwrap();
        }
        Remote::Sftp(server) => server.chmod(name, mode),
    }
    remote.browse("..").unwrap();
}

fn remote_mode(remote: &mut Remote, name: &str) -> Option<u32> {
    let listing = remote.browse("site").unwrap();
    remote.browse("..").unwrap();
    listing.entries.iter().find(|e| e.name == name)?.mode
}

#[test]
fn dropped_items() {
    let root = tempfile::tempdir().unwrap();
    let path = |name: &str| root.path().join(name);
    fs::write(path("file.txt"), b"text").unwrap();
    fs::create_dir(path("folder")).unwrap();
    let mut paths = vec!["file.txt".into(), path("gone.txt"), path("file.txt")];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(path("file.txt"), path("link")).unwrap();
        paths.push(path("link"));
    }
    paths.push(path("folder"));
    let found = batch::dropped(&paths);
    assert_eq!(found.len(), paths.len());
    let names: Vec<_> = found.iter().flatten().map(|item| &item.name[..]).collect();
    assert_eq!(names, ["file.txt", "folder"]);
    assert!(found[2].is_some());
}

#[test]
fn interrupted_download() {
    let root = tempfile::tempdir().unwrap();
    let job = task("test", false);
    let path = root.path().join("test");
    let stop = Stop::default();
    let mut saved = None;
    let mut flow = Flow {
        job: &job,
        stop: &stop,
        progress: &mut |_, _| {},
        saved: &mut saved,
        server: "loopback",
    };
    let bytes = vec![57u8; 400_000];
    for mode in ["changed", "boundary", "corrupt", "resume"] {
        let _ = flow.saved.take();
        let open = |flow: &mut Flow<'_>| {
            Partial::open(
                flow,
                &path,
                "/source".into(),
                Some(400_000),
                Some("date".into()),
            )
            .unwrap()
        };
        let partial = open(&mut flow);
        assert!(matches!(
            partial.receive(&bytes[..200_000], &mut flow),
            Err(NETWORK)
        ));
        assert!(flow.saved.is_some());
        if mode == "corrupt" {
            fs::write(flow.saved.as_ref().unwrap().test_path(), b"bad").unwrap();
            assert_eq!(open(&mut flow).test_path().metadata().unwrap().len(), 0);
            continue;
        }
        let resumed = open(&mut flow);
        let mut stream = bytes.clone();
        if mode == "changed" || mode == "boundary" {
            stream[if mode == "changed" { 0 } else { 199_999 }] = 0;
            assert!(matches!(
                resumed.receive(&stream[..], &mut flow),
                Err(download::CHANGED)
            ));
            assert!(!path.exists());
        } else {
            let received = resumed.receive(&stream[..], &mut flow).unwrap();
            received.finish(false, &flow).unwrap();
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }
}

// The app closes: a process that ends runs no destructor, so the unfinished file is deleted by its path.
#[test]
fn closed_app() {
    let root = tempfile::tempdir().unwrap();
    let job = task("test", false);
    let path = root.path().join("test");
    let stop = Stop::default();
    let mut flow = Flow {
        job: &job,
        stop: &stop,
        progress: &mut |_, _| {},
        saved: &mut None,
        server: "loopback",
    };
    let bytes = vec![57u8; 400_000];
    let date = || Some("date".into());
    let files = || fs::read_dir(root.path()).unwrap().count();
    for received in [200_000, 400_000] {
        let _ = flow.saved.take();
        let partial =
            Partial::open(&mut flow, &path, "/source".into(), Some(400_000), date()).unwrap();
        let result = partial.receive(&bytes[..received], &mut flow);
        assert_eq!(files(), 1);
        match result {
            Ok(partial) => assert_eq!(partial.finish(false, &flow), Ok(400_000)),
            Err(error) => assert_eq!(error, NETWORK),
        }
        stop.discard();
        assert_eq!(files(), usize::from(received == 400_000));
    }
    assert_eq!(fs::read(&path).unwrap(), bytes);
}
