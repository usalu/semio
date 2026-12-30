import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { manyFailures, largeFailures } from "./regression-gate.mjs";
const require = createRequire(process.cwd() + "/package.json");
const Ajv = require("ajv");
const schema = JSON.parse(await readFile(new URL("./regression-gate-oracle.schema.json", import.meta.url)));
const vectors = JSON.parse(await readFile(new URL("./regression-gate-vectors.json", import.meta.url)));
const ajv = new Ajv();
for (const [name, validate, mutate] of [["many", manyFailures, row => row.live.added--], ["large", largeFailures, row => row.stored.added[0] = 0.1]]) {
  const oracle = ajv.compile(schema.definitions[name]);
  const valid = structuredClone(vectors[name]), invalid = structuredClone(valid); mutate(invalid);
  for (const row of [valid, invalid]) assert.equal(validate(row).length === 0, oracle(row));
}
console.log("PASS: Ajv agrees on successful and wrong-count/value result vectors");
