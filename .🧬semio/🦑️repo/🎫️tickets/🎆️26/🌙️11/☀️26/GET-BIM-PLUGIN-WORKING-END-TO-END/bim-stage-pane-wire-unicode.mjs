import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "schedule-outline-disabled-pane-lifecycle");
const sourcePin = "3fa552feb103b461d9f9c27e28a212f4bcaab9c8c3637bd81e1b8c6aee39dd69";
const out = path.join(gen, "bim-pane-wire-unicode-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;

fs.mkdirSync(out, { recursive: true });
function write(target, before, content) {
    const after = sha(content);
    fs.writeFileSync(path.join(out, after), content);
    return { stage: "host", path: target, before, after, source: "object" };
}
const shared = fs.readFileSync(path.join(ticket, "bim-pane-wire-text.ts"), "utf8");
const anchor = 'const text=(v:unknown,max:number):v is string=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).length<=max;';
const changes = ["pane-lifecycle.ts", "pane-refresh.ts"].map(name => {
    const row = rows.find(row => row.path.endsWith("/🛤️poll-lanes/" + name));
    assert(row);
    const original = fs.readFileSync(path.join(source, row.after));
    assert.equal(sha(original), row.after);
    const s = original.toString();
    assert.equal(s.split(anchor).length, 2);
    return write(row.path, row.after, 'import { paneWireText as text } from "./pane-wire-text.ts";\n' + s.replace(anchor + "\n", ""));
});
const target = changes[0].path.replace(/[^/]+$/, "pane-wire-text.ts");
assert(!rows.some(row => row.path === target));
changes.push(write(target, null, shared));
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
