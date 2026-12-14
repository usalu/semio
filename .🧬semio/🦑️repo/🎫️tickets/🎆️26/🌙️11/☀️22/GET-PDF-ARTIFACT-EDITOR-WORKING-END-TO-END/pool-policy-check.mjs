import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";

const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file";
const schema = JSON.parse(readFileSync(`${base}/🧬️schema/🔣️.json`, "utf8"));
const policy = JSON.parse(readFileSync(`${base}/🔣️.json`, "utf8"));
const validate = new Ajv({ allErrors: true }).compile({ ...schema, $ref: "#/definitions/Policy" });
assert.ok(validate(policy), JSON.stringify(validate.errors));
for (const mutate of [
  p => { delete p.pool; },
  p => { p.pool.concurrency = 0; },
  p => { p.pool.maximumConcurrency = 0; },
  p => { p.pool.graceMs = -1; },
  p => { p.pool.tickMs = 0; },
  p => { p.pool.tickMs = 2147483648; },
  p => { p.pool.variables.jobs = "bad-name"; },
  p => { delete p.pool.variables.progress; },
  p => { p.pool.unexpected = true; },
]) {
  const invalid = structuredClone(policy);
  mutate(invalid);
  assert.equal(validate(invalid), false);
}
console.log("Policy valid; nine invalid pool variants rejected by Ajv");
