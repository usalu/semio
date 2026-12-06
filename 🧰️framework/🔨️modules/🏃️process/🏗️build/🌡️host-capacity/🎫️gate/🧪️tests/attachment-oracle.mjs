import { deepStrictEqual, strictEqual } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const read = path => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const schema = read("../../🧬️schema/🔣️.json");
const corpus = read("./attachments.json");
const validator = new Ajv({strict: false});
validator.addSchema(schema);
const valid = validator.compile({$ref: schema.$id + "#/definitions/Grant/properties/attachments"});

for (const test of corpus.schemaChecks) strictEqual(valid(test.roots), test.accepted, test.name);
const roots = count => Array.from({length: count}, (_, i) => ({pid: i + 1, startMs: 10, bootAtMs: 1}));
strictEqual(valid(roots(corpus.maximumRoots)), true);
strictEqual(valid(roots(corpus.maximumRoots + 1)), false);

const bootTolerance = schema.definitions.Protocol.const.bootToleranceMilliseconds;
const same = (left, right) => left?.pid === right.pid && left.startMs === right.startMs
    && Math.abs(left.bootAtMs - right.bootAtMs) <= bootTolerance;
const observed = new Map();
let revision = 1;
for (const test of corpus.checks) {
    const {root} = test;
    const existing = observed.get(root.pid);
    let accepted;
    if (test.op === "verify") {
        accepted = test.minimum <= 64 && same(existing, root);
    } else {
        accepted = valid([root]) && Math.abs(root.bootAtMs - 100) <= bootTolerance;
        if (accepted) {
            let replaced = false;
            if (test.departed !== undefined) replaced = observed.delete(test.departed);
            if (!same(existing, root)) {
                observed.set(root.pid, root);
                replaced = true;
            }
            if (replaced) revision += 1;
        }
    }
    strictEqual(accepted, test.accepted, test.name);
    strictEqual(revision, test.revision, test.name);
    deepStrictEqual([...observed.keys()].sort((a, b) => a - b), test.pids, test.name);
}
