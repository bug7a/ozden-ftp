/* Bismillah */

/*
view.js — Ozden FTP v0.3
The connection bar, two file tables and transfer status in OzdenUI Minimal.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

const query = new URLSearchParams(location.search);
const dark = query.has("dark") || (!query.has("light") && matchMedia("(prefers-color-scheme: dark)").matches);
const styleName = dark ? "minimalDark" : "minimal";
// (paper is also the color the window opens in: show_window() of src-tauri/src/main.rs)
const colors = dark ? {
    paper: "#1A1A19", text: "#EDEDEB", muted: "#ADAFAF", line: White(.17), strip: "#232423",
    green: "#7FE3B5", red: "#FF9F93", folder: "#EFBA62", file: "#A0A8B4", blue: "#93BFFF",
} : {
    paper: "#FFFFFF", text: "#232526", muted: "#656B73", line: Black(.15), strip: "#F6F7F8",
    green: "#187958", red: "#AD3D31", folder: "#D79933", file: "#808994", blue: "#386AA7",
};
const rule = "1px solid " + colors.line;
const paths = {
    info: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M12 11v6 M12 7.5v.2",
    external: "M14 4h6v6 M20 4L10 14 M10 5H5a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-5",
    chevron: "M9 5l7 7-7 7",
    computer: "M3 4h18v12H3z M12 16v4 M7 20h10",
    server: "M3 4h18v6H3z M3 14h18v6H3z M7 7h.1 M7 17h.1",
    folder: "M2 6Q2 4 4 4h6l2 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2Z",
    add: "M2 6Q2 4 4 4h6l2 3h8q2 0 2 2v9q0 2-2 2H4q-2 0-2-2Z M12 10.5v6 M9 13.5h6",
    file: "M5 3h9l5 5v13H5z M14 3v6h5 M9 13h6 M9 17h4",
    code: "M8 7l-5 5 5 5 M16 7l5 5-5 5 M14 4l-4 16",
    down: "M5 9l7 7 7-7",
    up: "M5 11l7-7 7 7 M12 5v15",
    refresh: "M20 5v6h-6 M20 11a8 8 0 1 0-2 7",
    more: "M5 12h.3 M12 12h.3 M19 12h.3",
    right: "M3 12h17 M14 5l7 7-7 7",
    left: "M21 12H4 M10 5l-7 7 7 7",
    trash: "M4 6h16 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7",
    key: "M14 13a5.5 5.5 0 1 0-3-3l-8 8v3h4v-3h3v-2z M16 7h.1",
    clear: "M6 6l12 12 M6 18L18 6",
    star: "M12 2l3 6.5 7 .8-5.2 5.1 1.4 7L12 18l-6.2 3.4 1.4-7L2 9.3l7-.8z",
    lock: "M5 10h14v11H5z M8 10V7a4 4 0 0 1 8 0v3 M12 14v3",
};

function lineIcon(key, color = "#202020", solid = false) {
    const fill = solid ? color : "none";
    const width = key === "more" ? 3.5 : 1.8;
    const svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" stroke="' + color +
        '" fill="' + fill + '" stroke-linecap="round" stroke-linejoin="round" stroke-width="' + width +
        '"><path d="' + paths[key] + '"/></svg>';
    return "data:image/svg+xml;utf8," + encodeURIComponent(svg);
}

function mark(name, color, size, solid = false) {
    const icon = Icon({ width: size, height: size, shrink: 0 });
    icon.load(lineIcon(name, color, solid));
    return icon;
}

function caption(text, params = {}) {
    return Label({ plainText: text, fontSize: 12, textColor: colors.muted, shrink: 0, ...params });
}

function stretchLabel(text, params = {}) {
    return caption(text, { width: 1, grow: 1, ellipsis: 1, css: { minWidth: "0px" }, ...params });
}

function tool(key, title, action) {
    const button = SmartButton({
        styleName, labelText: "", iconFile: lineIcon(key), ariaLabel: tx(title), onClick: action,
        style: { box: { borderColor: "transparent" } },
    });
    button.tooltip = Tooltip({ target: button, hintText: tx(title), hintPosition: "bottom", styleName });
    return button;
}

function field(title, placeholder = "", width = "100%") {
    const params = { onChange: updateSites, styleName, titleText: tx(title), placeholder, width, required: 0, minLength: 0,
        maxLength: 255, warningText: "" };
    let input;
    if (title === "Password") {
        // WHY no rightPadding: the field places the eye at its end and keeps the text off it by its own padding.
        input = PasswordField({ ...params, showPasswordHintText: tx("Show password"),
            hidePasswordHintText: tx("Hide password") });
        input.input.inputElement.autocomplete = "off";
    } else {
        input = TextField({ ...params, rightPadding: 10 });
    }
    input.css = { minWidth: "0px" };
    if (width !== "100%") input.shrink = 0;
    input.on("keydown", function (self, event) {
        if (event.key === "Enter" && !app.connected) toggleConnection();
    });
    return input;
}

function connectionBar() {
    HGroup({ height: 76, gap: 12, padding: [16, 14], align: "left bottom", shrink: 0,
        clipContent: 0, css: { borderBottom: rule } });
        VGroup({ width: 106, height: "auto", align: "left top", gap: 4, shrink: 0, clipContent: 0 });
            caption(tx("Protocol"));
            app.protocol = SelectBox({
                styleName, width: 106, value: "ftps", searchable: 0, ariaLabel: tx("Protocol"),
                options: [{ value: "ftps", label: "FTPS" }, { value: "ftp", label: "FTP" },
                    { value: "sftp", label: "SFTP" }],
                onChange: protocolChanged,
            });
        endGroup();
        app.host = field("Host", "ftp.example.com");
        app.port = field("Port", "21", 64);
        app.port.setValue("21");
        app.username = field("Username");
        app.password = field("Password");
        app.connect = SmartButton({
            styleName, width: 120, tone: dark ? "inkDark" : "ink",
            labelText: tx("Connect"), onClick: toggleConnection,
        });
        app.connect.shrink = 0;
    endGroup();
}

function entryMark(name, directory) {
    const isCode = /\.(js|ts|css|json|php|html?|xml|py|rs)$/i.test(name);
    if (directory) return mark("folder", colors.folder, 16, true);
    if (isCode) return mark("code", colors.blue, 16);
    return mark("file", colors.file, 16);
}

function fileNameCell(cell, name, row) {
    entryMark(name, row.data.directory);
    Box({ width: 8, height: 1, color: "transparent", shrink: 0 });
    stretchLabel(name, { fontSize: 13, textColor: colors.text, title: name });
}

function fileTable(pane) {
    const table = DataTable({
        styleName, width: "100%", height: 1, grow: 1, idKey: "name", multiple: 1, rowHeight: 32,
        emptyText: tx("Folder is empty"), noResultText: tx("No matches"),
        style: { box: { border: 0, round: 0 }, titleRow: { color: colors.strip } },
        columns: [
            { key: "name", title: tx("Name"), minWidth: 130, createView: fileNameCell },
            { key: "bytes", title: tx("Size"), align: "right", width: 88, cellStyle: { fontSize: 12, textColor: colors.muted } },
            { key: "date", title: tx("Modified"), width: 153, cellStyle: { fontSize: 12, textColor: colors.muted } },
        ],
        onSelect: paint,
        onRowDoubleClick: function (self, row) {
            if (row.data.directory) browse(pane, row.data.name);
        },
        onContextMenu: (self, row, column, x, y) => showMenu(pane, x, y),
    });
    table.css = { minHeight: "0px" };
    table.on("keydown", function (self, event) {
        const entry = table.getSelectedData();
        if (event.key === "Enter" && entry?.directory) browse(pane, entry.name);
    });
    return table;
}

function createPane(pane) {
    const side = pane.remote ? "Server" : "Computer";
    const direction = pane.remote ? "Download" : "Upload";
    pane.menu = ContextMenu({ styleName, items: [] });
    pane.panel = VGroup({ width: 1, grow: 1, gap: 0, css: { minWidth: "0px" } });
        HGroup({ height: 52, padding: [14, 0], gap: 9, shrink: 0, align: "left center" });
            mark(pane.remote ? "server" : "computer", colors.text, 18);
            stretchLabel(tx(side), { bold: 1, fontSize: 14, textColor: colors.text });
            pane.filter = SearchInput({ styleName, width: 136, placeholder: tx("Filter"), clearOnEscape: 1,
                onChange: function (input) {
                    pane.table.search(input.getSearchText(), "name");
                    paint();
                },
            });
            pane.send = SmartButton({ styleName, iconFile: lineIcon(pane.remote ? "left" : "right"),
                labelText: tx(direction), onClick: () => transfer(pane) });
        endGroup();
        pane.tools = HGroup({ height: 40, shrink: 0, padding: [10, 0], gap: 3, align: "left center",
            css: { borderTop: rule, borderBottom: rule } });
            pane.up = tool("up", "Up one folder", () => browse(pane, ".."));
            if (!pane.remote) pane.choose = tool("folder", "Choose folder", chooseFolder);
            pane.location = stretchLabel("", { textColor: colors.text, css: { margin: "0 5px", minWidth: "0px" } });
            pane.refresh = tool("refresh", "Refresh", () => browse(pane));
            pane.add = tool("add", "New folder", () => edit(pane, "create"));
            pane.more = tool("more", "More actions", () => showMenu(pane));
        endGroup();
        pane.table = fileTable(pane);
        if (pane.remote) {
            pane.offline = VGroup({ height: 1, grow: 1, gap: 9, align: "center center", css: { borderTop: rule } });
                mark("server", colors.muted, 34);
                caption(tx("Connect to a server"), { fontSize: 15, bold: 1, textColor: colors.text });
                caption(tx("Enter the connection details above."));
            endGroup();
        }
        pane.count = HGroup({ height: 30, shrink: 0, align: "left center", padding: [14, 0], css: { borderTop: rule } });
            pane.summary = stretchLabel("");
        endGroup();
    endGroup();
}

function createWindow() {
    document.documentElement.lang = isTurkish ? "tr" : "en";
    page.color = colors.paper;
    app.root = VGroup({ left: 0, top: 0, gap: 0, align: "left top" });
        siteBar();
        connectionBar();
        HGroup({ grow: 1, height: 1, gap: 0, css: { minHeight: "0px" } });
            createPane(app.local);
            Box({ width: 1, height: "100%", color: colors.line, shrink: 0 });
            createPane(app.remote);
        endGroup();
        createQueue();
        app.progress = Box({ height: 2, width: "0%", shrink: 0, color: colors.green });
        HGroup({ height: 35, padding: [14, 0], gap: 8, align: "left center", shrink: 0,
            color: colors.strip, css: { borderTop: rule } });
            app.dot = Box({ width: 7, height: 7, round: 4, shrink: 0 });
            app.state = caption("");
            Box({ width: 1, height: 14, color: colors.line, shrink: 0 });
            app.status = stretchLabel(tx("Ready"), { role: "status" });
            app.security = caption("");
        endGroup();
    endGroup();
}
