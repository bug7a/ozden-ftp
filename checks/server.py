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
import stat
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
            # "strict" refuses a rename onto a name that is taken, "hidden" does not list a name with a dot.
            for path in ("strict/page.html", "strict/locked.txt", "strict/stuck.txt", "hidden/.htaccess",
                         "hidden/.user.ini", "hidden/.well-known/old.txt"):
                path = root / "data" / path
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"old")
            (root / "data/hidden/.link").symlink_to(root / "data/timeline.txt")

        (root / "data" / "anycase").mkdir()
        (root / "data" / "mixed").mkdir()
        (root / "data" / "abrupt").mkdir()
        for name in ("source.bin", "nosize.bin"):
            (root / "data" / "abrupt" / name).write_bytes(bytes(range(256)) * 1024)
        # What the folder "mixed" shows besides its files: itself with its whole path, a name that is not UTF-8
        # and a line nobody can read.
        old_name = "ürün.txt".encode("iso-8859-9")
        mixed_list = [b"-rw-r--r--   1 user  staff   3 Dec 13 17:21 " + old_name + b"\r\n",
                      b"?????????? ? ?     ?       ?            ? lost.txt\r\n"]
        mixed_mlsd = [b"type=cdir;modify=20261213172100; /mixed\r\n",
                      b"type=file;size=3;modify=20261213172100; " + old_name + b"\r\n",
                      b"type=OS.unix=socket;modify=20261213172100; lost.txt\r\n"]

        # A port that is taken but never listens: a firewall in front of the data ports.
        closed = socket.socket()
        closed.bind(("127.0.0.1", 0))

        # The disk of a Mac opens a name in any spelling. On a Linux server a name is its bytes ("anycase": as on Windows).
        class ExactFiles(AbstractedFS):
            # Windows keeps no permission bits, so the server remembers the ones it is given.
            modes = {}

            def chmod(self, path, mode):
                super().chmod(path, mode)
                self.modes[path] = mode

            def with_mode(self, found, path):
                if os.name != "nt" or path not in self.modes:
                    return found
                return os.stat_result((stat.S_IFMT(found.st_mode) | self.modes[path], *found[1:]))

            def lstat(self, path):
                return self.with_mode(super().lstat(path), path)

            def stat(self, path):
                return self.with_mode(super().stat(path), path)

            # IIS refuses this. "locked.txt" takes only its own old file back, "stuck.txt" nothing.
            def rename(self, src, dst):
                name = Path(dst).name
                refused = name == "stuck.txt" or name == "locked.txt" and not src.endswith(".old")
                if self.cwd == "/strict" and (refused or os.path.lexists(dst)):
                    raise FileExistsError(17, "File exists")
                super().rename(src, dst)
                self.modes[dst] = self.modes.pop(src, 0o666)

            # vsftpd leaves these names out of the listing of a folder, but shows one that is asked for alone.
            def listdir(self, path):
                return [name for name in super().listdir(path)
                        if not (Path(path).name == "hidden" and name.startswith("."))]

            def validpath(self, path):
                path = Path(path)
                if root / "data/anycase" in path.parents:
                    return super().validpath(str(path))
                return super().validpath(str(path)) and not any(
                    os.path.lexists(part) and part.name not in os.listdir(part.parent)
                    for part in (path, *path.parents) if root / "data" in part.parents)

            def format_list(self, *args, **kwargs):
                yield from super().format_list(*args, **kwargs)
                yield from mixed_list if self.cwd == "/mixed" else ()

            def format_mlsx(self, *args, **kwargs):
                yield from super().format_mlsx(*args, **kwargs)
                yield from mixed_mlsd if self.cwd == "/mixed" else ()

        private = root / "data/hidden/.htaccess"
        if not window:
            private.chmod(0o600)
            ExactFiles.modes[str(private)] = 0o600

        class Handler(TLS_FTPHandler if secure else FTPHandler):
            abstracted_fs = ExactFiles

            def ftp_PASV(self, line):
                if self.fs.cwd != "/closed":
                    return super().ftp_PASV(line)
                port = closed.getsockname()[1]
                self.respond(f"227 Entering passive mode (127,0,0,1,{port // 256},{port % 256}).")

            # A download the app has left early: most servers say 426, some another number (FileZilla Server: 425).
            def respond(self, resp, *args, **kwargs):
                if resp.startswith("426 ") and not secure:
                    resp = "451" + resp[3:]
                super().respond(resp, *args, **kwargs)

            # FileZilla Server does not know this command: it is only for a file that has other permissions.
            def ftp_SITE_CHMOD(self, path, mode):
                if stat.S_IMODE(self.fs.lstat(path).st_mode) == int(mode, 8):
                    self.respond("500 Nothing to change.")
                    return
                return super().ftp_SITE_CHMOD(path, mode)

            def ftp_MDTM(self, path):
                if Path(path).name == "unknown.txt":
                    self.respond("502 No file timestamp.")
                    return
                return super().ftp_MDTM(path)

            def ftp_SIZE(self, path):
                if Path(path).name == "nosize.bin":
                    self.respond("502 No file size.")
                    return
                return super().ftp_SIZE(path)

            authorizer = DummyAuthorizer()
            authorizer.add_user("test", "loopback", str(root / "data"), perm="elradfmwM")

        class QuotaData(Handler.dtp_handler):
            # A folder named "full" runs out of space in the middle of an upload.
            def handle_read(self):
                full = self.receive and Path(self.file_obj.name).parent.name == "full"
                if full and self.tot_bytes_received > 65536:
                    self._resp = ("552 Disk quota exceeded.", lambda *args, **kwargs: None)
                    self.close()
                    return
                super().handle_read()

            handle_read_event = handle_read

        if secure:
            # MLSD names the permission bits, as ProFTPD and Pure-FTPd do ("0644", not Python's "0o644"). In "hidden"
            # only LIST shows them (FileZilla Server).
            class Files(ExactFiles):
                def format_mlsx(self, *args, **kwargs):
                    fact = b"unix.other=" if self.cwd == "/hidden" else b"unix.mode=0"
                    for line in super().format_mlsx(*args, **kwargs):
                        yield line.replace(b"unix.mode=0o", fact)

            # The data connection must resume the TLS session of the login (vsftpd: require_ssl_reuse).
            class ReuseData(Handler.dtp_handler):
                def handle_ssl_established(self):
                    if not openssl.SSL_session_reused(self.socket._ssl):
                        self._resp = ("522 SSL connection failed: session reuse required",
                                      lambda *args, **kwargs: None)
                        self.close()
                        return
                    super().handle_ssl_established()

                # In the folder "abrupt" the data connection ends without the goodbye of TLS (close_notify).
                def _do_ssl_shutdown(self):
                    if not self.cmd_channel or self.cmd_channel.fs.cwd != "/abrupt":
                        super()._do_ssl_shutdown()
                        # On Windows pyftpdlib never lets go of a connection that the app has left.
                        if os.name != "nt" or not self._ssl_closing:
                            return
                    self._ssl_established = False
                    self.close()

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
                assert not list((root / "data").rglob("ozden-*"))
                assert (root / "data/www").is_symlink() and (root / "data/hidden/.link").is_symlink()
                assert (root / "data/strict/page.html").read_bytes() == b"new"
                assert (root / "data/strict/locked.txt").read_bytes() == b"old"
                assert private.read_bytes() == b"new"
                assert ExactFiles.modes[str(private)] == 0o600
                assert os.name == "nt" or stat.S_IMODE(private.stat().st_mode) == 0o600
                known = root / "data/hidden/.well-known"
                assert sorted(path.name for path in known.iterdir()) == ["new.txt", "old.txt"]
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
