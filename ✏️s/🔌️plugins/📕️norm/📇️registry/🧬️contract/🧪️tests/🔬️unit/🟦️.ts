/** 🧪️ The wire readers refuse what the schema keyword refuses. */
import assert from "node:assert/strict";
import { test } from "node:test";
import { normWireNumber, normWireRange } from "../../🟦️.ts";

test("multipleOf 1 reads whole numbers only, as the evaluation does", () => {
  const read = normWireRange(normWireNumber, { minimum: 0, maximum: 3, multipleOf: 1 });
  assert.equal(read(2, "$.importanceClass"), 2);
  assert.throws(() => read(2.4, "$.importanceClass"), /importanceClass/);
  assert.throws(() => read(4, "$.importanceClass"));
});
