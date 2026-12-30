/** 🎨️ Independently checks the neutral Canvas2D image-layer fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
const fixture = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster-layer.json";
const expected = JSON.parse(await readFile(fixture, "utf8"));
const actual = JSON.parse(await readFile(process.argv[2] ?? fixture, "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["id", "transform", "segments", "image"], properties: { id: { type: "string" }, transform: { type: "array", minItems: 6, maxItems: 6, items: { type: "number" } }, segments: { type: "array", maxItems: 0 }, image: { type: "object", required: ["assetId", "width", "height"], properties: { assetId: { type: "string", pattern: "^wfc-grid2d-[0-9]+-[a-f0-9]{64}$" }, width: { const: 1 }, height: { const: 1 } } } } });
assert.ok(valid(actual), JSON.stringify(valid.errors));
assert.deepEqual(actual, expected);
console.log(process.argv[2] ? "Produced image layer matches the neutral fixture." : "Neutral image layer passes Ajv schema validation.");
