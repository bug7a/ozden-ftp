# Bismillah
#
# Ozden FTP v0.3.4 — Isolated FTP/FTPS integration check.
#
# Started Date: December 2026
# Webpage: https://bug7a.github.io/
#
# Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
# Licensed under the Apache License, Version 2.0
# SPDX-License-Identifier: Apache-2.0

import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import sys

from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.filesystems import AbstractedFS
from pyftpdlib.handlers import FTPHandler, TLS_FTPHandler
from pyftpdlib.ioloop import IOLoop
from pyftpdlib.servers import FTPServer
from OpenSSL._util import lib as openssl


def check(secure, window=False):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory).resolve()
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
            # A link in the folder must not stop an upload with another name.
            (root / "data" / "www").symlink_to(root / "data" / "timeline.txt")

        # A port that is taken but never listens: a firewall in front of the data ports.
        closed = socket.socket()
        closed.bind(("127.0.0.1", 0))

        # The disk of a Mac opens a name in any spelling. On a Linux server a name is its bytes.
        class ExactFiles(AbstractedFS):
            def validpath(self, path):
                path = Path(path)
                return super().validpath(str(path)) and not any(
                    os.path.lexists(part) and part.name not in os.listdir(part.parent)
                    for part in (path, *path.parents) if root / "data" in part.parents)

        class Handler(TLS_FTPHandler if secure else FTPHandler):
            abstracted_fs = ExactFiles

            def ftp_PASV(self, line):
                if self.fs.cwd != "/closed":
                    return super().ftp_PASV(line)
                port = closed.getsockname()[1]
                self.respond(f"227 Entering passive mode (127,0,0,1,{port // 256},{port % 256}).")

            def ftp_MDTM(self, path):
                if Path(path).name == "unknown.txt":
                    self.respond("502 No file timestamp.")
                    return
                return super().ftp_MDTM(path)

            authorizer = DummyAuthorizer()
            authorizer.add_user("test", "loopback", str(root / "data"), perm="elradfmwM")

        class QuotaData(Handler.dtp_handler):
            # A folder named "full" runs out of space in the middle of an upload.
            def handle_read(self):
                if self.receive and "/full/" in self.file_obj.name and self.tot_bytes_received > 65536:
                    self._resp = ("552 Disk quota exceeded.", lambda *args, **kwargs: None)
                    self.close()
                    return
                super().handle_read()

            handle_read_event = handle_read

        if secure:
            # MLSD names the permission bits, as ProFTPD and Pure-FTPd do ("0644", not Python's "0o644").
            class Files(ExactFiles):
                def format_mlsx(self, *args, **kwargs):
                    for line in super().format_mlsx(*args, **kwargs):
                        yield line.replace(b"unix.mode=0o", b"unix.mode=0")

            # The data connection must resume the TLS session of the login (vsftpd: require_ssl_reuse).
            class ReuseData(Handler.dtp_handler):
                def handle_ssl_established(self):
                    if not openssl.SSL_session_reused(self.socket._ssl):
                        self._resp = ("522 SSL connection failed: session reuse required",
                                      lambda *args, **kwargs: None)
                        self.close()
                        return
                    super().handle_ssl_established()

            def on_connect(self):
                self._current_facts.append("unix.mode")
            Handler.on_connect = on_connect
            Handler.abstracted_fs = Files
            Handler.dtp_handler = ReuseData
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
            Handler.dtp_handler = QuotaData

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
                assert (root / "data/www").is_symlink()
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
            closed.close()


if __name__ == "__main__":
    if "--window" in sys.argv:
        check(False, window=True)
    else:
        check(False)
        check(True)
