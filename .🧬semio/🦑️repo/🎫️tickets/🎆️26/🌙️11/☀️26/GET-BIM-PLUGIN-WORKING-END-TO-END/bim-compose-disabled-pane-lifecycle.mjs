import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const out = path.join(gen, "schedule-outline-disabled-pane-lifecycle");
const schema = JSON.parse(fs.readFileSync(path.join(ticket, "bim-source-layer-review.schema.json")));
const verify = new Ajv().compile(schema);
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const layers = [
    [
        "schedule-outline-disabled-pane-refresh-coordinator",
        "8d777d8c1795d24e119f3f9d7c7e2f238da5fb1fc4dcec9eb75ef5a2222ec692"
    ],
    [
        "bim-pane-lifecycle-poll-port-stage",
        "155bb2e60d1d1ebaa2156bccfd4b5ad64dac6f954df70a52feac0fd5362e960e"
    ],
    [
        "bim-pane-lifecycle-owner-binding-stage",
        "e51caedaa15ec29717c61bab484e7b8fbd4d8c8287c50e5de3d060cf6579c886"
    ],
    [
        "bim-pane-publication-drain-stage",
        "fe75c6d497fadeaa34f73620fcc31ab4c97479f4ba3460f4138a21d42cfde0d6"
    ]
];
const current = new Map();
for (const [index, [name, reviewPin]] of layers.entries()) {
    const dir = path.join(gen, name);
    const review = fs.readFileSync(path.join(dir, "review.json"));
    assert.equal(sha(review), reviewPin, name);
    const { changes } = JSON.parse(review);
    const seen = new Set();
    for (const { path: target, before, after, source, stage } of changes) {
        assert(!seen.has(target), target);
        seen.add(target);
        const prior = current.get(target);
        if (index > 0) {
            assert.equal(before, prior?.after ?? null, target);
            assert.equal(stage, "host", target);
        }
        assert.equal(source, "object", target);
        const object = path.join(dir, after);
        assert.equal(sha(fs.readFileSync(object)), after, target);
        current.set(target, { stage, path: target, before: prior ? prior.before : before, after, source, object });
    }
}
const changes = [...current.values()].map(({ object, ...row }) => row);
const review = { schema: "semio.bim.source-layer-review/v1", changes };
assert(verify(review), JSON.stringify(verify.errors));
fs.mkdirSync(out, { recursive: true });
for (const { object, after } of current.values()) {
    fs.copyFileSync(object, path.join(out, after));
}
const serialized = JSON.stringify(review, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), serialized);
console.log(JSON.stringify({ reviewSha256: sha(serialized), changes: changes.length }));
