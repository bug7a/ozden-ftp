# Bismillah
#
# Ozden FTP v0.3.1 — Isolated FTP/FTPS integration check.
#
# Started Date: December 2026
# Webpage: https://bug7a.github.io/
#
# Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
# Licensed under the Apache License, Version 2.0
# SPDX-License-Identifier: Apache-2.0

import os
from pathlib import Path
import subprocess
import tempfile
import time
import sys

from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.handlers import FTPHandler, TLS_FTPHandler
from pyftpdlib.ioloop import IOLoop
from pyftpdlib.servers import FTPServer


def check(secure, window=False):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        (root / "data").mkdir()
        env = dict(os.environ)
        env.pop("OZDEN_TEST_CERT", None)

        if not window:
            stamp = int(time.time() // 60 - 5) * 60 + 55
            env["OZDEN_TEST_STAMP"] = str(stamp)
            for name in ("timeline.txt", "unknown.txt"):
                path = root / "data" / name
                path.write_bytes(b"newer remote")
                os.utime(path, (stamp, stamp))

        class Handler(TLS_FTPHandler if secure else FTPHandler):
            def ftp_MDTM(self, path):
                if Path(path).name == "unknown.txt":
                    self.respond("502 No file timestamp.")
                    return
                return super().ftp_MDTM(path)

            authorizer = DummyAuthorizer()
            authorizer.add_user("test", "loopback", str(root / "data"), perm="elradfmw")

        if secure:
            Handler.tls_control_required = Handler.tls_data_required = True
            Handler.certfile = env["OZDEN_TEST_CERT"] = str(root / "server.pem")
            Handler.keyfile = str(root / "server.key")
            subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                            "-keyout", Handler.keyfile, "-out", Handler.certfile, "-days", "1",
                            "-subj", "/CN=localhost", "-addext", "subjectAltName=DNS:localhost",
                            "-addext", "extendedKeyUsage=serverAuth"], check=True, stderr=subprocess.PIPE)
        else:
            # Exercise the legacy LIST fallback as well as MLSD on the TLS server.
            Handler.proto_cmds = Handler.proto_cmds.copy()
            Handler.proto_cmds.pop("MLSD")

        server = FTPServer(("127.0.0.1", 0), Handler, ioloop=IOLoop())
        env["OZDEN_TEST_PORT"] = str(server.socket.getsockname()[1])
        command = ["cargo", "test", "--locked", "files::checks::round_trip", "--", "--exact", "--ignored"]
        if window:
            source = root / "local"
            (source / "download").mkdir(parents=True)
            content = bytes(range(256)) * 1024
            (source / "örnek.bin").write_bytes(content)
            (source / "batch-assets" / "empty").mkdir(parents=True)
            (source / "batch-assets" / "nested.bin").write_bytes(content)
            (source / "batch-data.bin").write_bytes(content)
            (source / "drop.bin").write_bytes(content)
            env["OZDEN_TEST_FOLDER"] = str(source)
            command = ["cargo", "run", "--locked", "--features", "window-check"]
        try:
            with subprocess.Popen(command, env=env) as process:
                deadline = time.monotonic() + 180
                try:
                    while process.poll() is None:
                        server.ioloop.loop(timeout=.05, blocking=False)
                        if time.monotonic() > deadline:
                            raise TimeoutError("Transfer test timed out")
                    if process.returncode:
                        raise subprocess.CalledProcessError(process.returncode, command)
                finally:
                    if process.poll() is None:
                        process.terminate()
            if not window:
                assert (root / "data/timeline.txt").read_bytes() == b"latest local"
                assert (root / "data/unknown.txt").read_bytes() == b"newer remote"
                assert not list((root / "data").rglob("ozden-*.part"))
            if window:
                if (source / "download" / "örnek.bin").read_bytes() != content:
                    raise ValueError("Desktop transfer changed the file")
                for item in ("batch-data.bin", "batch-assets/nested.bin"):
                    if (source / "download" / item).read_bytes() != content:
                        raise ValueError("Folder transfer changed the file")
                if not (source / "download/batch-assets/empty").is_dir():
                    raise ValueError("Empty folder lost")
                if (root / "data/drop.bin").read_bytes() != content:
                    raise ValueError("External drop lost")
                print("Desktop file, folder, empty folder and external path checks passed")
        finally:
            server.close_all()


if __name__ == "__main__":
    if "--window" in sys.argv:
        check(False, window=True)
    else:
        check(False)
        check(True)
