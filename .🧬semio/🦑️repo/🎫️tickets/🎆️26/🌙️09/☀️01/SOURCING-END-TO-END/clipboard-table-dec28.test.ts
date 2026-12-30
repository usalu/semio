import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import { tsvFormatRows } from "d3-dsv";
const fixture = JSON.parse(readFileSync(new URL("./clipboard-table-dec28.json", import.meta.url), "utf8"));

test("the shell's HTML-only clipboard path emits portable table text", async () => {
    const { htmlClipboardItemTextV1, htmlClipboardTableTextV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/📊️table-paste/🟦️.ts");
    const { window } = new JSDOM();
    for (const {html, value} of fixture.inputs) {
        const expected = value ? tsvFormatRows(value) : undefined;
        assert.equal(htmlClipboardTableTextV1(html, window.document), expected);
        const clipboard = {read: async () => [{types: ["text/html"], getType: async () => new Blob([html], {type:"text/html"})}]};
        assert.equal(await htmlClipboardItemTextV1(clipboard as unknown as Clipboard, window.document), expected);
    }
});
