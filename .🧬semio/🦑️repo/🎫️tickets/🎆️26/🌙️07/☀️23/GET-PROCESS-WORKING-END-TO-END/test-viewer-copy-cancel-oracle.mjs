/** 🧪 Validate the shared cancel/copy outcomes through an independent Ajv contract. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const input = JSON.parse(readFileSync(process.argv[2], "utf8"));
const caseSchema = (generationOffset, refused, writes) => ({
  type: "object",
  additionalProperties: false,
  required: ["generationOffset", "refused", "writes"],
  properties: { generationOffset: { const: generationOffset }, refused: { const: refused }, writes: { const: writes } },
});
const validate = new Ajv().compile({
  type: "array", minItems: 3, maxItems: 3,
  items: [caseSchema(1, true, 1), caseSchema(0, false, 0), caseSchema(null, false, 1)],
});
assert.ok(validate(input), JSON.stringify(validate.errors));
for (const index of input.keys()) {
  const altered = structuredClone(input);
  altered[index].writes = 1 - altered[index].writes;
  assert.equal(validate(altered), false, `case ${index} must reject the opposite clipboard outcome`);
}
console.log("Viewer Copy cancellation contract passed three outcomes and three opposite-write refusals");
