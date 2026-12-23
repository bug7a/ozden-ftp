# Bismillah
#
# Ozden FTP v0.3.4 — Loopback SFTP check with ephemeral host and user keys.
#
# Started Date: December 2026
# Webpage: https://bug7a.github.io/
#
# Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
# Licensed under the Apache License, Version 2.0
# SPDX-License-Identifier: Apache-2.0

import asyncio
import os
from pathlib import Path
import stat
import tempfile
import asyncssh


async def check():
    # A server has a key of each type, as OpenSSH makes them.
    host, rsa, ecdsa = (asyncssh.generate_private_key(kind)
                        for kind in ("ssh-ed25519", "ssh-rsa", "ecdsa-sha2-nistp256"))
    user = asyncssh.generate_private_key("ssh-ed25519")

    # The account "asks" has no password method, only questions (a server with PAM, FreeBSD).
    class TestServer(asyncssh.SSHServer):
        def begin_auth(self, username):
            self.asks = username == "asks"
            return True

        def password_auth_supported(self):
            return not self.asks

        def kbdint_auth_supported(self):
            return self.asks

        def get_kbdint_challenge(self, username, lang, submethods):
            return "", "", "", [("Password: ", False)]

        def validate_kbdint_response(self, username, responses):
            return list(responses) == ["loopback"]

        def validate_password(self, username, password):
            return username == "test" and password == "loopback"

        def public_key_auth_supported(self):
            return True

        def validate_public_key(self, username, key):
            return username == "test" and key == user.convert_to_public()

    class TestFiles(asyncssh.SFTPServer):
        # Windows keeps no permission bits, so the server remembers the ones it is given.
        modes = {b"/fixed/private.txt": 0o600}
        listed = []

        def with_mode(self, attrs, path):
            if os.name == "nt" and path in self.modes:
                attrs.permissions = attrs.permissions & ~0o7777 | self.modes[path]
            return attrs

        def lstat(self, path):
            return self.with_mode(asyncssh.SFTPAttrs.from_local(super().lstat(path)), path)

        async def scandir(self, path):
            self.listed.append(path)
            async for item in super().scandir(path):
                self.with_mode(item.attrs, path.rstrip(b"/") + b"/" + item.filename)
                yield item

        def posix_rename(self, oldpath, newpath):
            if newpath.endswith(b"/keep.bin"):
                raise asyncssh.SFTPOpUnsupported("No replacement")
            super().posix_rename(oldpath, newpath)
            self.modes[newpath] = self.modes.pop(oldpath, 0o666)

        # A server over an object store: every file has the same permissions, and no change of them.
        def setstat(self, path, attrs):
            if b"/fixed/" in path:
                raise asyncssh.SFTPOpUnsupported("No permissions")
            super().setstat(path, attrs)
            if attrs.permissions is not None:
                self.modes[path] = stat.S_IMODE(attrs.permissions)

        # In the middle of a file: no space in the folder "full", the connection lost in "cut".
        def stop(self, file_obj, offset):
            folder = Path(os.fsdecode(file_obj.name)).parent.name
            if offset > 65536 and folder == "full":
                raise asyncssh.SFTPFailure("Refused")
            if offset > 65536 and folder == "cut":
                self.connection.abort()

        def write(self, file_obj, offset, data):
            self.stop(file_obj, offset)
            return super().write(file_obj, offset, data)

        def read(self, file_obj, offset, size):
            self.stop(file_obj, offset)
            return super().read(file_obj, offset, size)

    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for folder in ("full", "cut"):
            (root / "server" / folder).mkdir(parents=True)
            (root / "server" / folder / "source.bin").write_bytes(bytes(600_001))
        (root / "server/deep/one/two").mkdir(parents=True)
        (root / "server/fixed").mkdir()
        (root / "server/fixed/page.html").write_bytes(b"old")
        (root / "server/fixed/page.html").chmod(0o644)
        (root / "server/fixed/private.txt").write_bytes(b"old")
        (root / "server/fixed/private.txt").chmod(0o600)
        key = root / "test-key"
        key.write_bytes(user.export_private_key("openssh", passphrase="test-phrase"))
        key.chmod(0o600)
        async with await asyncssh.create_server(
            TestServer, "127.0.0.1", 0, server_host_keys=[rsa, ecdsa, host],
            sftp_factory=lambda chan: TestFiles(chan, chroot=str(root / "server"))
        ) as listener:
            env = dict(os.environ, OZDEN_TEST_PORT=str(listener.get_port()),
                       OZDEN_TEST_KEY=str(key), OZDEN_TEST_HASH=host.get_fingerprint(),
                       OZDEN_TEST_RSA=rsa.get_fingerprint(), OZDEN_TEST_ECDSA=ecdsa.get_fingerprint())
            proc = await asyncio.create_subprocess_exec(
                "cargo", "test", "--locked", "ssh_transfer", "--", "--ignored", env=env)
            try:
                if await asyncio.wait_for(proc.wait(), 120):
                    raise RuntimeError("SFTP test failed")
                site = root / "server/site"
                assert (site / "keep.bin").read_bytes() == b"original"
                assert not list(site.glob("ozden-*.part"))
                fixed = root / "server/fixed"
                assert (fixed / "page.html").read_bytes() == b"new"
                assert (fixed / "private.txt").read_bytes() == b"old"
                assert sorted(path.name for path in fixed.iterdir()) == ["page.html", "private.txt"]
                # A file deep in the tree lists only its own folder: every other one costs time on a far server.
                assert (root / "server/deep/one/two/new.txt").read_bytes() == b"new"
                assert [path for path in TestFiles.listed if b"deep" in path] == [b"/deep/one/two"] * 2
            finally:
                if proc.returncode is None:
                    proc.terminate()
                    await proc.wait()


if __name__ == "__main__":
    asyncio.run(check())
