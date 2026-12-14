# Bismillah
#
# Ozden Transfer v0.3.1 — Loopback SFTP check with ephemeral host and user keys.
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
import tempfile
import asyncssh


async def check():
    host = asyncssh.generate_private_key("ssh-ed25519")
    user = asyncssh.generate_private_key("ssh-ed25519")

    class TestServer(asyncssh.SSHServer):
        def password_auth_supported(self):
            return True

        def validate_password(self, username, password):
            return username == "test" and password == "loopback"

        def public_key_auth_supported(self):
            return True

        def validate_public_key(self, username, key):
            return username == "test" and key == user.convert_to_public()

    class TestFiles(asyncssh.SFTPServer):
        def posix_rename(self, oldpath, newpath):
            if newpath.endswith(b"/keep.bin"):
                raise asyncssh.SFTPOpUnsupported("No replacement")
            return super().posix_rename(oldpath, newpath)

    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "server").mkdir()
        key = root / "test-key"
        key.write_bytes(user.export_private_key("openssh", passphrase="test-phrase"))
        key.chmod(0o600)
        async with await asyncssh.create_server(
            TestServer, "127.0.0.1", 0, server_host_keys=[host],
            sftp_factory=lambda chan: TestFiles(chan, chroot=str(root / "server"))
        ) as listener:
            env = dict(os.environ, OZDEN_TEST_PORT=str(listener.get_port()),
                       OZDEN_TEST_KEY=str(key), OZDEN_TEST_HASH=host.get_fingerprint())
            proc = await asyncio.create_subprocess_exec(
                "cargo", "test", "--locked", "ssh_transfer", "--", "--ignored", env=env)
            try:
                if await asyncio.wait_for(proc.wait(), 120):
                    raise RuntimeError("SFTP test failed")
                site = root / "server/site"
                assert (site / "keep.bin").read_bytes() == b"original"
                assert not list(site.glob("ozden-*.part"))
            finally:
                if proc.returncode is None:
                    proc.terminate()
                    await proc.wait()


if __name__ == "__main__":
    asyncio.run(check())
