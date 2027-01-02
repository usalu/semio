import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "schedule-outline-disabled-pane-refresh-coordinator");
const sourcePin = "8d777d8c1795d24e119f3f9d7c7e2f238da5fb1fc4dcec9eb75ef5a2222ec692";
const out = path.join(gen, "bim-pane-publication-drain-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;
const edits = JSON.parse(fs.readFileSync(path.join(ticket, "bim-pane-publication-drain-edits.json")));

fs.mkdirSync(out, { recursive: true });
const changes = edits.map(([suffix, edits]) => {
    const row = rows.find(row => row.path.endsWith(suffix));
    assert(row, suffix);
    const original = fs.readFileSync(path.join(source, row.after));
    assert.equal(sha(original), row.after);
    let result = original.toString();
    for (const [before, after] of edits) {
        assert.equal(result.split(before).length, 2, before);
        result = result.replace(before, () => after);
    }
    const after = sha(result);
    fs.writeFileSync(path.join(out, after), result);
    return { path: row.path, before: row.after, after, source: "object", stage: "host" };
});
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, sourcePin }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
