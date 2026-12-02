/** 🧿 Cross-check rollout coverage fixtures against exact sets expressed in JSON Schema. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const fixture = JSON.parse(readFileSync(new URL("./🧫️rollout-status.json", import.meta.url), "utf8"));
const exactSet = (entries: readonly string[]) => ({
  type: "array",
  items: { enum: entries },
  minItems: entries.length,
  maxItems: entries.length,
  uniqueItems: true,
});
const complete = new Ajv().compile({
  type: "object",
  required: ["drawings", "volumes", "queue", "reviews"],
  properties: {
    drawings: exactSet(["50"]),
    volumes: exactSet(["50", "500"]),
    queue: exactSet(["humans/example"]),
    reviews: exactSet(["done", "report"]),
  },
});
for (const test of fixture.cases) {
  assert.equal(complete(test) ? 0 : 1, test.exit, test.name);
}
console.log(`${fixture.cases.length} rollout coverage cases passed with Ajv`);

const unclaimed = new Set(fixture.claimChunks);
for (const test of fixture.claims) {
  const available = test.requested ? [test.requested].filter((id) => unclaimed.has(id)) : [...unclaimed].slice(0, 1);
  const accepts = new Ajv().compile(available.length ? { enum: available } : { type: "null" });
  assert(accepts(test.expected));
  if (test.expected) unclaimed.delete(test.expected);
}
console.log(`${fixture.claims.length} queue claim cases passed with Ajv`);
