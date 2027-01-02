import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { evaluateImmediatePartShrink } from "./immediate-part-shrink.mjs";
const fixture = JSON.parse(readFileSync(new URL("./immediate-part-shrink-fixture.json", import.meta.url), "utf8"));
const samples = () => structuredClone([fixture.before, fixture.shrunk, fixture.undone]);
assert.equal(evaluateImmediatePartShrink(samples()), "immediate visible part shrink and undo");
for (const mutate of [
  rows => rows[1].instances.push("copy:carton-large#3"),
  rows => rows[1].instances.splice(0),
  rows => rows[1].status = "Complete",
  rows => rows[2].run = "framework.toolRun.8",
  rows => rows[2].state = "free",
  rows => rows[2].quantity = 3,
]) {
  const rows = samples(); mutate(rows);
  assert.throws(() => evaluateImmediatePartShrink(rows));
}
console.log("Immediate part shrink evaluator checks passed; mounted behavior is untested.");
