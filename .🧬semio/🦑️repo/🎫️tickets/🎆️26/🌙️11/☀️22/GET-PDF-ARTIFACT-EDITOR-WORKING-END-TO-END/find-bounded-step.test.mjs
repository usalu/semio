import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { findStep } from "./find-bounded-step.mjs";

const {cases} = JSON.parse(readFileSync(new URL("./find-bounded-step-vectors.json", import.meta.url)));
for (const vector of cases) test(vector.name, () => {
  assert.deepEqual(findStep(vector), vector.expected);
});
