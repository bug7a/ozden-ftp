/* Bismillah */

/*
about-dialog.js — Ozden Transfer v0.3.2
Application details, contributors, project links and offline licenses.

Started Date: December 2026
Webpage: https://bug7a.github.io/

Copyright 2026 Bugra Ozden <bugra.ozden@gmail.com> (https://bug7a.github.io/)
Licensed under the Apache License, Version 2.0
SPDX-License-Identifier: Apache-2.0
*/

"use strict";

const AboutDialog = {
    tools: [
        ["basic.js", "JavaScript interface", "https://bug7a.github.io/basic.js/"],
        ["OzdenUI", "Components and the Minimal theme", "https://bug7a.github.io/js-components/"],
        ["OzdenUI for Tauri", "Desktop application template", "https://bug7a.github.io/ozdenui-tauri-template/"],
        ["OzdenUI skill", "OzdenUI guide for coding assistants", "https://github.com/bug7a/ozdenui-skills"],
        ["Tauri and Rust", "Desktop app and file transfers", "https://tauri.app/"],
    ],
    credits: [
        ["Buğra Özden", "Author · bug7a.github.io", "https://bug7a.github.io/"],
        ["OpenAI Codex", "Assisted with Ozden Transfer development", "https://openai.com/codex/"],
        ["Claude Code", "Helped build OzdenUI components and Tauri template", "https://claude.com/product/claude-code"],
        ["Source code", "github.com/bug7a/ozden-transfer", "https://github.com/bug7a/ozden-transfer"],
        ["Licenses", "Open source components and licenses"],
    ],
};

AboutDialog.open = async function () {
    const compact = window.innerHeight < 580;
    const version = await window.__TAURI__?.app?.getVersion().catch(() => "");
    return Dialog({
        styleName, width: 546, titleText: tx("About Ozden Transfer"),
        content: function (dialog) {
            HGroup({ width: "100%", height: "auto", align: "left center", gap: 12 });
                const logo = Icon({ width: 56, height: 56, shrink: 0 });
                logo.load("images/logo.png");
                VGroup({ height: "auto", width: 1, grow: 1, gap: 2, align: "left top" });
                    caption("Ozden Transfer", { bold: 1, textColor: colors.text, fontSize: 18 });
                    const prefix = version ? tx("Version") + " " + version + " · " : "";
                    caption(prefix + tx("Free and open source") + " (Apache 2.0)");
                    caption(tx("A minimal FTP, FTPS and SFTP client."), { textColor: colors.text, fontSize: 13 });
                endGroup();
            endGroup();
            VGroup({ width: "100%", height: "auto", align: "left top", gap: 0 });
                caption(tx("Made with"), { padding: [10, compact ? 2 : 5] });
                AboutDialog.tools.forEach(item => AboutDialog.createRow(dialog, item, compact));
            endGroup();
            VGroup({ width: "100%", height: "auto", align: "left top", gap: 0 });
                Box({ width: "100%", height: 1, color: colors.line, css: { marginBottom: "5px" } });
                AboutDialog.credits.forEach(item => AboutDialog.createRow(dialog, item, compact));
            endGroup();
        },
        buttons: [{ key: "close", text: tx("Close"), type: "primary" }],
    });
};

AboutDialog.createRow = function (dialog, [name, description, url], compact) {
    const title = tx(name);
    const detail = tx(description);
    const row = HGroup({
        width: "100%", height: "auto", gap: 12, padding: [10, compact ? 3 : 6], align: "left center",
        round: 6, clickable: 1, cursor: "pointer", role: url ? "link" : "button", tabIndex: 0,
        aria: { label: title + " · " + detail },
    });
        caption(title, { width: 136, fontSize: 13, bold: 1, textColor: colors.text });
        ScrollingText({ width: 1, grow: 1, labelText: detail, mode: "hover",
            style: { label: { fontSize: 12, textColor: colors.muted } } });
        mark(url ? "external" : "chevron", colors.muted, 15);
    endGroup();

    if (url) row.elem.title = url;

    async function open() {
        try {
            if (!url) await AboutDialog.openLicenses();
            else if (window.__TAURI__?.opener) await window.__TAURI__.opener.openUrl(url);
            else window.open(url, "_blank", "noopener,noreferrer");
        } catch {
            dialog.setStatus(tx(url ? "Could not open the link." : "Could not load licenses."), "error");
        }
    }
    row.onHoverChange((self, over) => { self.color = over ? colors.strip : "transparent"; });
    row.on("click", open);
    row.on("keydown", (self, event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        event.stopPropagation();
        if (!event.repeat) open();
    });
};

AboutDialog.openLicenses = async function () {
    const notices = await window.__TAURI__.core.invoke("third_party_notices");
    return Dialog({
        styleName, width: 680, titleText: tx("Licenses"),
        content: function () {
            const field = TextAreaField({
                styleName, width: "100%", height: 320, titleText: "", titlePosition: "above",
                required: 0, placeholder: "", minCharCount: 0, showCount: 0, maxLength: 0, value: notices,
            });
            // TextAreaField exposes read-only mode only through the native field.
            field.textareaElem.readOnly = true;
            field.textareaElem.spellcheck = false;
            field.textareaElem.setAttribute("aria-label", tx("Open source components and licenses"));
            caption("THIRD-PARTY-NOTICES.txt");
        },
        buttons: [{ key: "close", text: tx("Close"), type: "primary" }],
    });
};
