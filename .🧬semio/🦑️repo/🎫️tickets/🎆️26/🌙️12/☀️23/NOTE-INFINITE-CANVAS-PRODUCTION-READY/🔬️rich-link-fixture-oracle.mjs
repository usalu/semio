import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import lodash from "lodash";

const law = JSON.parse(await readFile(process.argv[2], "utf8"));
const oracle = new Ajv().compile({
  type: "object",
  required: ["initial", "selection", "invalid", "safe", "normalized", "expected", "existing", "placement"],
  properties: {
    initial: { type: "string", minLength: 1 },
    selection: { type: "array", minItems: 2, maxItems: 2, items: { type: "integer", minimum: 0 } },
    invalid: { type: "string" },
    safe: { type: "string" },
    normalized: { type: "string" },
    expected: { type: "array", minItems: 1 },
    existing: { type: "object" },
    placement: { type: "object" },
  },
});
assert(oracle(law), JSON.stringify(oracle.errors));
const [from, to] = law.selection;
assert(from < to && to <= law.initial.length);
assert.equal(new URL("https://" + law.safe).href, law.normalized);
assert.equal(new URL(law.invalid).protocol, "javascript:");
assert.deepEqual(law.expected, [{
  runs: [
    { text: law.initial.slice(0, from) },
    { text: law.initial.slice(from, to), link: law.normalized },
    { text: law.initial.slice(to) },
  ],
}]);
assert.deepEqual(law.existing.afterRemoval, [{
  runs: [{ text: lodash.map(law.existing.runs, "text").join("") }],
}]);
const expectedWidth = 256;
const expectedHeight = law.placement.viewport[1] - law.placement.insets.top - law.placement.insets.bottom - 8;
assert.deepEqual(law.placement.expected, {
  left: (law.placement.viewport[0] - 4 - expectedWidth) + "px",
  top: (law.placement.insets.top + 4) + "px",
  width: expectedWidth + "px",
  maxHeight: expectedHeight + "px",
});
console.log("PASS neutral fixture schema, WHATWG URL, selection, removal, and narrow placement");
