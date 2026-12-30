import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import lodash from "lodash";

const { sharedConflict: law } = JSON.parse(await readFile(process.argv[2], "utf8"));
const math = {
  type: "object", required: ["tex", "displayMode"],
  properties: { tex: { type: "string" }, displayMode: { type: "boolean" } },
};
const oracle = new Ajv().compile({
  type: "object", required: ["cases", "mathMerge"],
  properties: {
    cases: { type: "array", minItems: 2, items: {
      type: "object", required: ["kind", "base", "remote", "local"],
      properties: { kind: { enum: ["text", "math"] }, base: { type: "string" }, remote: { type: "string" }, local: { type: "string" } },
    } },
    mathMerge: {
      type: "object", required: ["base", "remote", "local", "expected"],
      properties: { base: math, remote: math, local: math, expected: math },
    },
  },
});
assert(oracle(law), JSON.stringify(oracle.errors));
const resolution = (base, remote, local) => {
  const versions = lodash.uniqWith([base, remote, local], lodash.isEqual);
  if (versions.length === 3) return "conflict";
  return lodash.isEqual(base, local) ? remote : local;
};
for (const row of law.cases) assert.equal(resolution(row.base, row.remote, row.local), "conflict");
const { base, remote, local, expected } = law.mathMerge;
const combined = lodash.mapValues(base, (entry, field) => resolution(entry, remote[field], local[field]));
assert.deepEqual(combined, expected);
assert.equal(resolution("actor old", "actor new", "actor old"), "actor new");
assert.equal(resolution("actor old", "same", "same"), "same");
console.log("PASS neutral edit conflict, untouched/converged decisions and independent math fields");
