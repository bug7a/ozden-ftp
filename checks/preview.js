/* Bismillah */

/*
preview.js — Ozden Transfer v0.3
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
    window.__TAURI__ = { app: { getVersion: async () => "0.3.2" }, core: {
        Channel: class {},
        async invoke(command, { request, progress }) {
            if (command !== "execute") throw new Error(command);
            if (request.kind === "sites") return [sample];
            if (request.kind === "connect") return structuredClone(remote);
            if (request.kind === "browse") return structuredClone(request.remote ? remote : local);
            if (request.kind === "transfer") {
                const job = request.job;
                const destination = job.upload ? remote : local;
                const source = job.upload ? local : remote;
                const row = source.entries.find(item => item.name === job.name);
                if (row.directory) return { status: "folder", children: [], skipped: 0 };
                const name = job.saveAs || job.name;
                const index = destination.entries.findIndex(item => item.name === name);
                if (index >= 0 && job.policy === "ask") {
                    return { status: "conflict", source: row.modified, destination: destination.entries[index].modified };
                }
                if (index >= 0 && job.policy === "skip") return { status: "skipped" };
                progress.onmessage([row.size, 0]);
                if (index >= 0) destination.entries[index] = { ...row, name };
                else destination.entries.push({ ...row, name });
                return { status: "done", bytes: row.size };
            }
        },
    } };
    window.previewTransfers = async function () {
        await window.preview();
        transfers.upload = true;
        transfers.running = true;
        transfers.rows = [folder("index.html",11922,1),folder("images/portfolio.zip",83886080,1),
            folder("sitemap.xml",1983,1)].map(entry => makeItem(entry));
        const [first, active] = transfers.rows;
        first.state = "Done";
        Object.assign(active, { state: "Transferring", start: performance.now() - 4000 });
        transfers.current = active;
        transfers.table.setRows(transfers.rows.map(queueRow));
        app.busy = true;
        paint();
        reportBytes(active, 33554432);
        note(active.job.name);
    };
    window.preview = async function () {
        sites.selector.setValue("sample");
        await toggleConnection();
        app.local.table.select("index.html");
    };
})();
