const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");

const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "stock-face.json"), "utf8"));
const valid = new Ajv().compile({
  type: "array", minItems: 1,
  items: { type: "object", required: ["id", "stock"], additionalProperties: false,
    properties: { id: { type: "string" }, stock: { type: "boolean" } } },
});
if (!valid(cases)) throw new Error(JSON.stringify(valid.errors));
for (const { id, stock } of cases) {
  const prefix = "beam.face.";
  const face = id.startsWith(prefix) ? id.slice(prefix.length) : "";
  const actual = id === "beam" || (/^(0|[1-9][0-9]*)$/.test(face) && BigInt(face) <= 4294967295n);
  if (actual !== stock) throw new Error(`unexpected ownership for ${id}`);
}
console.log(`validated ${cases.length} stock selection cases`);
