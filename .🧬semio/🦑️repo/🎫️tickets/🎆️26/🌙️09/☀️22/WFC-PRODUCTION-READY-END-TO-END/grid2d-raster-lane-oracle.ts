/** 🧪️ Independently checks the raster-source lane as JSON with Ajv. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
const fixture = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster-lane.json";
const expected = JSON.parse(await readFile(fixture, "utf8"));
const actual = JSON.parse(await readFile(process.argv[2] ?? fixture, "utf8"));
const valid = new Ajv().compile({ type: "array", items: { type: "array", minItems: 2, maxItems: 2, items: [{ type: "string", pattern: "^wfc-grid2d-[0-9]+$" }, { type: "string", pattern: "^data:image/png;base64,[A-Za-z0-9+/]*={0,2}$" }] } });
assert.ok(valid(actual), JSON.stringify(valid.errors));
assert.deepEqual(actual, expected);
console.log(process.argv[2] ? "Produced raster lane matches the neutral JSON fixture." : "Neutral raster lane passes Ajv schema validation.");
