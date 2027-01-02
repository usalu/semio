import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-disabled-boundary-worker");
const sourcePin = "4d710d2bdccf172de2a14a5d87d3052eb9abd23722258cc5be2fd8a1280392c0";
const out = path.join(gen, "bim-pane-target-text-stage");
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
const changes = [
    change("pane-wire-text.ts", s => s + fs.readFileSync(path.join(ticket, "bim-pane-target-text.ts"), "utf8")),
    change("pane-refresh.ts", s =>
        edit(s, "import { paneWireText as text }", "import { paneWireTarget as text }")),
    change("pane-lifecycle.ts", s => {
        s = edit(s, "import { paneWireText as text }", "import { paneWireText as text, paneWireTarget }");
        return edit(s, "text(mount.windowId,256)||!text(mount.kind,256)", "paneWireTarget(mount.windowId,256)||!paneWireTarget(mount.kind,256)");
    }),
];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
