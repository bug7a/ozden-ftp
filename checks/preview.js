/* Bismillah */

/*
preview.js — Ozden FTP v0.2
Browser-only fixture for the OzdenUI screenshot tool.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

(() => {
    const folder = (name, size, hours) => ({
        name, directory: size === null, size: size || 0, modified: 1797157200 - hours * 3600,
    });
    const local = { path: "/Users/demo/Sites/portfolio", skipped: 0, entries: [
        folder("assets", null, 1), folder("css", null, 2), folder("images", null, 3),
        folder("scripts", null, 5), folder("about.html", 6350, 6), folder("contact.html", 4567, 7),
        folder("favicon.png", 44021, 12), folder("index.html", 11922, 1), folder("README.md", 1251, 34),
        folder("robots.txt", 96, 36), folder("sitemap.xml", 1983, 78),
    ] };
    const remote = { path: "/public_html", skipped: 0, entries: [
        folder("assets", null, 14), folder("css", null, 15), folder("images", null, 17),
        folder("scripts", null, 22), folder(".htaccess", 723, 35), folder("about.html", 6350, 12),
        folder("contact.html", 4567, 19), folder("favicon.png", 44021, 22), folder("index.html", 10029, 10),
        folder("robots.txt", 96, 36), folder("sitemap.xml", 1983, 78),
    ] };
    const sample = { name: "Portfolio", id: "sample", kept: false, last: null,
        target: {host: "ftp.example.com", port: 22, user: "demo", protocol: "sftp", key: ""},
        bookmarks: { "Portfolio": {local: local.path, remote: remote.path} } };
    window.__TAURI__ = { core: {
        Channel: class {},
        async invoke(command, { request, progress }) {
            if (command !== "execute") throw new Error(command);
            if (request.kind === "sites") return [sample];
            if (request.kind === "connect") return structuredClone(remote);
            if (request.kind === "browse") return structuredClone(request.remote ? remote : local);
            if (request.kind === "transfer") {
                const destination = request.upload ? remote : local;
                const source = request.upload ? local : remote;
                const row = source.entries.find(item => item.name === request.name);
                const index = destination.entries.findIndex(item => item.name === request.name);
                if (index >= 0 && !request.replace) throw "File exists";
                progress.onmessage(row.size);
                if (index >= 0) destination.entries[index] = row;
                else destination.entries.push(row);
            }
        },
    } };
    window.preview = async function () {
        sites.selector.setValue("sample");
        await toggleConnection();
        app.local.table.select("index.html");
    };
})();
