/* Bismillah */

/*

sample.js - the demo of the website of Ozden FTP v0.1

THE SAMPLE ANSWERS OF THE DEMO: it stands in the place of the Rust side of the app (window.__TAURI__), so the real
window of the app (ozden-ftp/ui/) works in a browser. Two trees of files in the memory of the page: a computer and a
server. Nothing is read from the computer of the visitor and nothing is sent: a reload starts over.
- It answers the requests of execute() in ui/app.js with the shapes of src-tauri/src/main.rs (Request, Reply) and with
  the same error texts, so the app translates them.
- THE SCENES: ?scene=folders (the default), queue, conflict, server. Each does what a person would do after the start
  (choose a site, connect, press Upload). They use these names of the app: app, sites.selector, toggleConnection,
  transfer, app.local.table. A changed name there leaves the demo at its first screen.

Started Date: December 2026
Webpage: https://bug7a.github.io/ozden-ftp/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0

*/

"use strict";

(function () {

    const KB = 1024;
    const MB = 1024 * 1024;
    const HOUR = 3600; // s
    const NOW = Math.floor(Date.now() / 1000);

    const ANSWER_MS = 120; // an answer of the server: short, but seen
    const CONNECT_MS = 450;
    const SPEED = 7 * MB; // of a transfer, in a second
    const SHORTEST_COPY_MS = 180;
    const STEP_MS = 100;

    const LOCAL_HOME = "/Users/demo/Sites/portfolio";
    const REMOTE_HOME = "/public_html";

    // Licenses, in the About window of the app: the app carries the whole file, the demo only says where it is
    const NOTICES = "The app carries the licenses of all its open source parts. They are in this file:\n\n"
        + "https://github.com/bug7a/ozden-ftp/blob/main/THIRD-PARTY-NOTICES.txt";

    const ERRORS = {
        disconnected: "Connection lost. Reconnect to the server.",
        local: "Check the local path, permissions and available space.",
        refused: "Server refused the operation. Check permissions and the file name.",
        exists: "An item with that name already exists.",
        notEmpty: "The folder is not empty.",
        unreachable: "Cannot reach the server. Check the host and port.",
        duplicate: "Choose a unique name.",
        noPassword: "Enter a password to save it.",
        canceled: "Canceled",
    };

    // *** THE FILES: a folder is { directory, modified, children: { name: node } }, a file { size, modified }

    const file = function (size, hoursAgo) {
        return { directory: false, size: Math.round(size), modified: NOW - hoursAgo * HOUR };
    };

    const folder = function (hoursAgo, children = {}) {
        return { directory: true, size: 0, modified: NOW - hoursAgo * HOUR, children: children };
    };

    const createLocalFiles = function () {
        return folder(0, { Users: folder(0, { demo: folder(0, {
            Sites: folder(1, {
                portfolio: folder(1, {
                    css: folder(2, { "print.css": file(1.4 * KB, 70), "site.css": file(18.2 * KB, 2) }),
                    gallery: folder(1, {
                        drafts: folder(3),
                        "harbor-at-dawn.jpg": file(6.4 * MB, 3),
                        "lighthouse.jpg": file(4.8 * MB, 3),
                        "old-town.jpg": file(8.1 * MB, 4),
                        "rooftops.jpg": file(5.2 * MB, 4),
                        "short-film.mp4": file(38 * MB, 5),
                        "captions.json": file(2.3 * KB, 1),
                    }),
                    images: folder(26, { "cover.jpg": file(412 * KB, 26), "logo.svg": file(3.1 * KB, 200) }),
                    js: folder(5, { "gallery.js": file(6.7 * KB, 5), "menu.js": file(2.9 * KB, 90) }),
                    "about.html": file(6.2 * KB, 30),
                    "contact.html": file(4.5 * KB, 31),
                    "favicon.png": file(11 * KB, 200),
                    "index.html": file(11.6 * KB, 1),
                    "README.md": file(1.2 * KB, 34),
                    "robots.txt": file(96, 220),
                    "sitemap.xml": file(1.9 * KB, 6),
                }),
                shop: folder(50, { "index.html": file(9.4 * KB, 50), "prices.csv": file(22 * KB, 52) }),
            }),
            Documents: folder(80, { "hosting-notes.txt": file(2.2 * KB, 80) }),
            Downloads: folder(8),
        }) }) });
    };

    const createRemoteFiles = function () {
        return folder(0, {
            backup: folder(170, { "site-november.zip": file(64 * MB, 170) }),
            logs: folder(3, { "access.log": file(5.3 * MB, 0), "error.log": file(48 * KB, 9) }),
            public_html: folder(12, {
                css: folder(40, { "print.css": file(1.4 * KB, 70), "site.css": file(17.5 * KB, 40) }),
                images: folder(26, { "cover.jpg": file(412 * KB, 26), "logo.svg": file(3.1 * KB, 200) }),
                js: folder(90, { "menu.js": file(2.9 * KB, 90) }),
                ".htaccess": file(723, 340),
                "about.html": file(6.2 * KB, 30),
                "contact.html": file(4.5 * KB, 31),
                "favicon.png": file(11 * KB, 200),
                "index.html": file(9.8 * KB, 40),
                "robots.txt": file(96, 220),
                "sitemap.xml": file(1.7 * KB, 42),
            }),
        });
    };

    const state = {
        local: { root: createLocalFiles(), path: LOCAL_HOME },
        remote: { root: createRemoteFiles(), path: REMOTE_HOME },
        isConnected: false,
        canceledJob: 0,
        sites: [],
        trusted: ["sftp.example.com"], // the servers whose fingerprint was accepted
    };

    const partsOf = function (path) {
        return path.split("/").filter(Boolean);
    };

    // The node of a path, or null
    const findNode = function (side, path) {
        return partsOf(path).reduce(function (node, name) {
            return node && node.directory && Object.hasOwn(node.children, name) ? node.children[name] : null;
        }, side.root);
    };

    const joinPath = function (path, name) {
        return (path == "/") ? "/" + name : path + "/" + name;
    };

    const parentOf = function (path) {
        return "/" + partsOf(path).slice(0, -1).join("/");
    };

    const entriesOf = function (node) {
        return Object.entries(node.children).map(function ([name, child]) {
            return { name: name, directory: child.directory, size: child.size, modified: child.modified };
        });
    };

    const listingOf = function (side, path) {
        const node = findNode(side, path);
        if (!node || !node.directory) throw (side == state.remote) ? ERRORS.refused : ERRORS.local;
        return { path: path, skipped: 0, entries: entriesOf(node) };
    };

    const openFolder = function (side, target) {
        let path = side.path;
        if (target == "..") path = parentOf(path);
        else if (target.startsWith("/")) path = target;
        else if (target) path = joinPath(path, target);
        const listing = listingOf(side, path);
        side.path = path;
        return listing;
    };

    // *** THE SITES

    const createSite = function (id, name, target, kept, bookmarks = {}) {
        return { id: id, name: name, target: target, kept: kept, last: null, bookmarks: bookmarks };
    };

    const createTarget = function (protocol, host, port, user) {
        return { protocol: protocol, host: host, port: port, user: user, key: "" };
    };

    state.sites = [
        createSite("portfolio", "Portfolio", createTarget("sftp", "sftp.example.com", 22, "demo"), true, {
            "Pictures": { local: LOCAL_HOME + "/images", remote: REMOTE_HOME + "/images" },
            "Style sheets": { local: LOCAL_HOME + "/css", remote: REMOTE_HOME + "/css" },
        }),
        createSite("shop", "Shop", createTarget("ftps", "ftp.example.com", 21, "shop"), true),
        createSite("staging", "Staging", createTarget("sftp", "staging.example.com", 22, "demo"), true),
    ];

    const findSite = function (id) {
        const site = state.sites.find(function (item) { return item.id == id; });
        if (!site) throw "Site not found.";
        return site;
    };

    const isSameTarget = function (a, b) {
        return Object.keys(a).every(function (key) { return a[key] === b[key]; });
    };

    const saveSite = function (op) {
        const name = op.name.trim();
        const isTaken = state.sites.some(function (site) {
            return site.id != op.id && site.name.toLowerCase() == name.toLowerCase();
        });
        if (!name || isTaken) throw ERRORS.duplicate;
        const old = state.sites.find(function (site) { return site.id == op.id; });
        const isSame = old && isSameTarget(op.target, old.target);
        if (op.keep && !op.password && !(isSame && old.kept)) throw ERRORS.noPassword;
        const site = createSite(op.id || "site-" + Date.now(), name, op.target, op.keep, isSame ? old.bookmarks : {});
        if (isSame) site.last = old.last;
        state.sites = state.sites.filter(function (item) { return item != old; }).concat(site);
        state.sites.sort(function (a, b) { return a.name.localeCompare(b.name); });
    };

    const changeBookmark = function (op) {
        const bookmarks = findSite(op.id).bookmarks;
        if (!op.pair) {
            delete bookmarks[op.name];
            return;
        }
        if (Object.hasOwn(bookmarks, op.name)) throw ERRORS.duplicate;
        bookmarks[op.name] = op.pair;
    };

    const answerSites = function (op) {
        if (op.action == "save") saveSite(op);
        if (op.action == "bookmark") changeBookmark(op);
        if (op.action == "remember") findSite(op.id).last = op.pair;
        if (op.action == "delete") state.sites = state.sites.filter(function (site) { return site.id != op.id; });
        return structuredClone(state.sites);
    };

    // *** THE CONNECTION: only the hosts of example.com answer, every password is right

    const connect = async function (request) {
        const host = request.target.host.toLowerCase();
        await wait(CONNECT_MS);
        if (!host.endsWith("example.com")) throw ERRORS.unreachable;
        if (request.target.protocol == "sftp" && !state.trusted.includes(host)) {
            // WHY the whole question: it is the approval too (Store::verify in src-tauri/src/sites.rs)
            const question = "VERIFY SHA256:pX7uQ2mVt0cJY9e4LrW1nHk8sZaB5dFgRo3iTyEwN6M";
            if (request.approval != question) throw question;
            state.trusted.push(host);
        }
        state.isConnected = true;
        state.remote.path = REMOTE_HOME;
        return listingOf(state.remote, REMOTE_HOME);
    };

    // *** THE CHANGES IN A FOLDER

    const changeFolder = function (side, edit) {
        const children = findNode(side, side.path).children;
        if (edit.action == "create") {
            if (Object.hasOwn(children, edit.name)) throw ERRORS.exists;
            children[edit.name] = folder(0);
        }
        if (edit.action == "rename") {
            if (Object.hasOwn(children, edit.to)) throw ERRORS.exists;
            children[edit.to] = children[edit.name];
            delete children[edit.name];
        }
        if (edit.action == "delete") {
            const node = children[edit.name];
            if (node.directory && Object.keys(node.children).length) throw ERRORS.notEmpty;
            delete children[edit.name];
        }
    };

    // *** A TRANSFER: one file, or one folder (it answers with what is in it, the app puts that into its queue)

    const copyFolder = function (source, destination, name) {
        const there = destination.children[name];
        if (there && !there.directory) throw ERRORS.exists;
        if (!there) destination.children[name] = folder(0);
        return { status: "folder", children: entriesOf(source), skipped: 0 };
    };

    const copyFile = async function (job, source, destination, progress) {
        const name = job.saveAs || job.name;
        const there = Object.hasOwn(destination.children, name) ? destination.children[name] : null;
        if (there && there.directory) throw ERRORS.exists;
        if (there && job.policy == "skip") return { status: "skipped" };
        if (there && job.policy == "ask") return { status: "conflict", source: source.modified, destination: there.modified };
        if (there && job.policy == "newer" && source.modified <= there.modified) return { status: "skipped" };

        await sendBytes(job, source.size, progress);
        destination.children[name] = { directory: false, size: source.size, modified: Math.floor(Date.now() / 1000) };
        return { status: "done", bytes: source.size };
    };

    // The time a file of this size takes, told step by step as the app expects: [sent, where it began]
    const sendBytes = async function (job, size, progress) {
        const duration = Math.max(SHORTEST_COPY_MS, size / SPEED * 1000);
        const startedAt = performance.now();
        let passed = 0;
        while (passed < duration) {
            await wait(STEP_MS);
            if (state.canceledJob == job.id) throw ERRORS.canceled;
            passed = performance.now() - startedAt;
            progress.onmessage([Math.min(size, Math.round(size * passed / duration)), 0]);
        }
    };

    const transferJob = async function (job, progress) {
        const from = job.upload ? state.local : state.remote;
        const to = job.upload ? state.remote : state.local;
        const below = job.parents.map(function (name) { return "/" + name; }).join("");
        const source = findNode(from, joinPath(from.path + below, job.name));
        const destination = findNode(to, to.path + below);
        if (!source || !destination) throw job.upload ? ERRORS.refused : ERRORS.local;
        await wait(ANSWER_MS);
        return job.directory ? copyFolder(source, destination, job.name) : copyFile(job, source, destination, progress);
    };

    // *** THE PLACE OF THE RUST SIDE

    const wait = function (ms) {
        return new Promise(function (resolve) { setTimeout(resolve, ms); });
    };

    const answer = async function (request, progress) {
        if (request.kind == "sites") return answerSites(request.op);
        if (request.kind == "connect") return connect(request);
        if (request.kind == "disconnect") {
            state.isConnected = false;
            return "done";
        }

        const isRemote = request.remote || request.kind == "visit" || request.kind == "transfer";
        if (isRemote && !state.isConnected) throw ERRORS.disconnected;
        if (isRemote) await wait(ANSWER_MS);

        const side = request.remote ? state.remote : state.local;
        if (request.kind == "browse") return openFolder(side, request.target);
        if (request.kind == "choose") return openFolder(state.local, request.path);
        if (request.kind == "visit") {
            return { local: openFolder(state.local, request.pair.local), remote: openFolder(state.remote, request.pair.remote) };
        }
        if (request.kind == "change") changeFolder(side, request.edit);
        if (request.kind == "transfer") return transferJob(request.job, progress);
        return "done";
    };

    window.__TAURI__ = {
        core: {
            Channel: class {},
            invoke: async function (command, values) {
                if (command == "cancel_transfer") {
                    state.canceledJob = values.id;
                    return;
                }
                if (command == "third_party_notices") return NOTICES;
                return answer(values.request, values.progress);
            },
        },
        // WHY a folder of the sample: a page may not open the folders of the computer
        dialog: { open: async function (options) { return options.directory ? LOCAL_HOME : "/Users/demo/.ssh/id_ed25519"; } },
    };

    // *** THE FOCUS: while the site covers the demo (its frame is inert, until a click), a dialog of a scene must not
    // take the focus from the page. WHY here: an inert frame stops the visitor, not the focus() of its own scripts.

    const isCovered = function () {
        return window.frameElement != null && window.frameElement.inert;
    };

    const focusOfBrowser = HTMLElement.prototype.focus;
    HTMLElement.prototype.focus = function (...options) {
        if (!isCovered()) focusOfBrowser.apply(this, options);
    };

    // *** THE SCENES: the first steps of the demo, as a person would do them

    const START_TRIES = 100;
    const START_WAIT_MS = 50;

    const isAppReady = function () {
        return typeof app == "object" && app.status != null && !app.busy && sites.list.length > 0;
    };

    const openSite = function (id) {
        sites.selector.setValue(id);
        return toggleConnection();
    };

    const upload = function (name) {
        app.local.table.select(name);
        transfer(app.local);
    };

    const SCENES = {
        folders: async function () {
            await openSite("portfolio");
            app.local.table.select("index.html");
        },
        queue: async function () {
            await openSite("portfolio");
            upload("gallery");
        },
        conflict: async function () {
            await openSite("portfolio");
            upload("index.html");
        },
        server: function () {
            return openSite("staging");
        },
    };

    const playScene = async function () {
        for (let i = 0; i < START_TRIES && !isAppReady(); i++) await wait(START_WAIT_MS);
        const key = new URLSearchParams(location.search).get("scene");
        const scene = Object.hasOwn(SCENES, key) ? SCENES[key] : SCENES.folders;
        if (isAppReady()) await scene();
    };

    window.addEventListener("load", function () {
        playScene().catch(function (error) { console.warn("The demo:", error); });
    });

})();
