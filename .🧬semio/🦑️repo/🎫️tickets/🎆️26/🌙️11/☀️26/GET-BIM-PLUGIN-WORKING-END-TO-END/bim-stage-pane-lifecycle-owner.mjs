import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-poll-callgraph-stage");
const sourcePin = "e9df494c7758a50676a82e14603ac3ba3d04f14fd73a50eab1050d056cc7a9ea";
const nativePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const out = path.join(gen, "bim-pane-lifecycle-owner-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const base = fs.readFileSync(path.join(source, "review.json"));
const native = fs.readFileSync(path.join(gen, "bim-candidate-source-1625.json"));
assert.equal(sha(base), sourcePin);
assert.equal(sha(native), nativePin);
const row = JSON.parse(base).changes.find(change => change.path.includes("🧾️typed-operations/🦀️.rs"));
const original = fs.readFileSync(path.join(source, row.after));
assert.equal(sha(original), row.after);
const anchor = "pub mod pane_poll_custody;";
const input = original.toString();
assert.equal(input.split(anchor).length, 2);
assert(input.includes("const PANE_POLL_SCHEDULER_ENABLED: bool = false"));
const main = input.replace(anchor, anchor + '\n\n#[path = "pane-lifecycle-owner.rs"]\nmod pane_lifecycle_owner;');
const owner = row.path.replace("🦀️.rs", "pane-lifecycle-owner.rs");
assert(!fs.existsSync(path.join(JSON.parse(native).root, owner)));
fs.mkdirSync(out, { recursive: true });
const changes = [
    [row.path, row.after, Buffer.from(main)],
    [owner, null, fs.readFileSync(path.join(ticket, "bim-pane-lifecycle-owner.rs"))],
].map(([target, before, content]) => {
    const after = sha(content);
    fs.writeFileSync(path.join(out, after), content);
    return { path: target, before, after, source: "object", stage: "host" };
});
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, nativePin }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
