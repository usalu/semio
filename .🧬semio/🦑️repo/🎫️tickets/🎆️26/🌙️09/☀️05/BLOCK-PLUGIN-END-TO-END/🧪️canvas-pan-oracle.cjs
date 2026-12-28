const fs = require("node:fs"), Ajv = require("ajv/dist/2020"), { Vector2 } = require("three"), assert = require("node:assert/strict");
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🖱️input-contract/🎥️pan.json";
const fixture = JSON.parse(fs.readFileSync(file, "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["layers", "dragPixels", "expectedLeftX", "expectedRightX"], additionalProperties: false, properties: { layers: { type: "array", minItems: 1 }, dragPixels: { type: "number", exclusiveMinimum: 0 }, expectedLeftX: { type: "number" }, expectedRightX: { type: "number" } } });
assert.equal(valid(fixture), true);
const camera = new Vector2(0, 0), delta = new Vector2(fixture.dragPixels, 0);
assert.equal(camera.sub(delta).x, fixture.expectedLeftX);
assert.equal(camera.sub(delta).x, fixture.expectedRightX);
console.log("Ajv and Three.js independently validated pan fixture");
