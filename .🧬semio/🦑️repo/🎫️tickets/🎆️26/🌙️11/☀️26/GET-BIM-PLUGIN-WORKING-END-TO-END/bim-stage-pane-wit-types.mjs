import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const stage = path.join(gen, "pane-wit-types");
const input = path.join(stage, "wit");
const objects = path.join(gen, "bim-pane-disabled-boundary-native");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const reviewPin = "ae057f5c0b58bc56627b693d35f25041abe934fb72443ed34008a7c801f74eb0";
const prefix = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/";
const sha = bytes => Bun.SHA256.hash(bytes, "hex");

function pinned(file, expected) {
    const bytes = fs.readFileSync(file);
    assert.equal(sha(bytes), expected, file);
    return JSON.parse(bytes.toString());
}

const source = pinned(path.join(gen, "bim-candidate-source-1625.json"), sourcePin);
const review = pinned(path.join(objects, "review.json"), reviewPin);
const schema = path.join(source.root, prefix);
assert.equal(fs.realpathSync(schema), schema.replace(/\/$/u, ""));
const records = new Map();
for (const name of fs.readdirSync(schema, { recursive: true }).filter(name => name.endsWith(".wit"))) {
    assert.equal(path.basename(name), name, "Nested WIT requires explicit dependency mapping");
    const file = path.join(schema, name);
    assert(fs.lstatSync(file).isFile(), name);
    records.set(name, { file, before: null, based: true });
}
assert.equal(records.size, 18);
const edited = review.changes.filter(row => row.path.startsWith(prefix) && row.path.endsWith(".wit"));
assert.equal(edited.length, 4);
for (const { path: target, before, after } of edited) {
    const name = target.slice(prefix.length);
    assert.equal(path.basename(name), name);
    const prior = records.get(name);
    assert.equal(prior ? sha(fs.readFileSync(prior.file)) : null, before, target);
    const file = path.join(objects, after);
    assert(fs.lstatSync(file).isFile(), target);
    assert.equal(sha(fs.readFileSync(file)), after, target);
    records.set(name, { file, before, based: false });
}
assert.equal(records.size, 20);
fs.mkdirSync(input, { recursive: true });
assert(fs.lstatSync(input).isDirectory());
const inventory = [...records].sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b))).map(([name, row]) => {
    const bytes = fs.readFileSync(row.file);
    const output = path.join(input, name);
    if (!fs.existsSync(output)) fs.writeFileSync(output, bytes, { flag: "wx" });
    assert(fs.lstatSync(output).isFile(), name);
    assert(fs.readFileSync(output).equals(bytes), name);
    return { name, bytes: bytes.length, sha256: sha(bytes), frozen: row.based, ...(row.before ? { before: row.before } : {}) };
});
assert.deepEqual(fs.readdirSync(input).sort(), [...records.keys()].sort());
const receipt = JSON.stringify({ sourcePin, reviewPin, inventory }, null, 2) + "\n";
const inventoryFile = path.join(stage, "input.json");
if (!fs.existsSync(inventoryFile)) fs.writeFileSync(inventoryFile, receipt, { flag: "wx" });
assert.equal(fs.readFileSync(inventoryFile, "utf8"), receipt);
console.log(JSON.stringify({ files: inventory.length, inputSha256: sha(receipt) }));
