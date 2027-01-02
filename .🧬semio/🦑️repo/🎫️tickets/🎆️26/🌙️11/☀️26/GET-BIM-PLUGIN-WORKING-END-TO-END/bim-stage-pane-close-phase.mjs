import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-disabled-boundary-worker-turn");
const sourcePin = "d2888d8966694cceac763a44adf83ee8f486b317ca0b25a2d9671bab895e477c";
const out = path.join(gen, "bim-pane-close-phase-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;
const edits = JSON.parse(fs.readFileSync(path.join(ticket, "bim-pane-close-phase-edits.json")));

fs.mkdirSync(out, { recursive: true });
const changes = edits.map(([suffix, edits]) => {
    const row = rows.find(candidate => candidate.path.endsWith(suffix));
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
    return { stage: row.stage, path: row.path, before: row.after, after, source: "object" };
});
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
