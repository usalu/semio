import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { isEqual, pick } from "lodash";

const law = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/🔢️table-cell-authority.json", import.meta.url), "utf8"));
const cell = { type: "object", required: ["content"], properties: { content: { type: "string" } } };
const row = { type: "array", minItems: 2, items: cell };
const schema = {
  type: "object",
  required: ["id", "columns", "rows", "inserted", "wanted", "x", "movedX", "cases"],
  properties: {
    id: { type: "string", minLength: 1 }, columns: { type: "array", minItems: 2, uniqueItems: true, items: { type: "string" } },
    rows: { type: "array", minItems: 2, items: row }, inserted: row, wanted: { type: "string" },
    x: { type: "number" }, movedX: { type: "number" },
    cases: { type: "array", minItems: 3, uniqueItems: true, items: { enum: ["row insertion", "row reorder", "geometry"] } },
  },
};
assert(new Ajv().validate(schema, law));
const opening = { x: law.x, columns: law.columns, rows: law.rows };
const projection = {
  "row insertion": { ...opening, rows: [law.inserted, ...opening.rows] },
  "row reorder": { ...opening, rows: [...opening.rows].reverse() },
  geometry: { ...opening, x: law.movedX },
};
const cellMap = table => pick(table, ["columns", "rows"]);
const passes = law.cases.filter(change => isEqual(cellMap(opening), cellMap(projection[change])));
assert.deepEqual(passes, ["geometry"]);
assert.notEqual(law.x, law.movedX);
console.log("The independent table snapshot oracle accepts geometry and rejects both positional changes.");
