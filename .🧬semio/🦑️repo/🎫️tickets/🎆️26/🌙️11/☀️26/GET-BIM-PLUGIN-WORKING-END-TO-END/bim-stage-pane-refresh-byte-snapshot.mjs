import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-target-text-stage");
const sourcePin = "12b69307c7f759d3fa77d8ed4d1339a2ef4e0272aa24185883e6a2cae38ab696";
const out = path.join(gen, "bim-pane-refresh-byte-snapshot-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;

function edit(s, before, after) {
    assert.equal(s.split(before).length, 2, before);
    return s.replace(before, () => after);
}
function change(name, transform) {
    const row = rows.find(row => row.path.endsWith("/🛤️poll-lanes/" + name));
    assert(row, name);
    const original = fs.readFileSync(path.join(source, row.after));
    assert.equal(sha(original), row.after);
    const result = transform(original.toString());
    const after = sha(result);
    fs.writeFileSync(path.join(out, after), result);
    return { stage: "host", path: row.path, before: row.after, after, source: "object" };
}

fs.mkdirSync(out, { recursive: true });
const changes = [change("pane-refresh.ts", s => {
    const anchor = 'const MAX_U64=0xffffffffffffffffn,MAX_SAFE=BigInt(Number.MAX_SAFE_INTEGER);';
    const copy = fs.readFileSync(path.join(ticket, "bim-pane-refresh-byte-snapshot.ts"), "utf8");
    s = edit(s, anchor, anchor + copy);
    s = edit(s, '||!(window.viewState instanceof Uint8Array)||window.viewState.byteLength>MAX_VIEW_BYTES', "");
    s = edit(s, '  return {tag:"pane-refresh"', [
        "  const viewState = ownPaneViewBytes(window.viewState, MAX_VIEW_BYTES);",
        '  if (viewState === null) throw Error("pane-refresh-owner-mismatch");',
        '  return {tag:"pane-refresh"',
    ].join("\n"));
    return edit(s, "viewState:window.viewState.slice()", "viewState");
})];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
