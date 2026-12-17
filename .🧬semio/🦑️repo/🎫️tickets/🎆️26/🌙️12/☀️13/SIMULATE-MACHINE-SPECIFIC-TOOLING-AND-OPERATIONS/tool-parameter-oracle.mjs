import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { Vector3 } from "three";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const ajv = new Ajv();
const [diameter, depth] = [fixture.recipe.diameter, fixture.recipe.depth];
const validLength = ajv.compile({
  type: "array",
  minItems: 1,
  maxItems: 1,
  items: {
    type: "object",
    required: ["unit", "value"],
    properties: {
      unit: { const: "length" },
      value: { type: "number", exclusiveMinimum: 0, maximum: 1 },
    },
  },
});
const validCount = ajv.compile({ type: "integer", minimum: 0, maximum: 1 });

for (const row of fixture.cases) {
  const invalid = [diameter, depth].filter(
    (id) => !validLength(row.parameters.filter(([name]) => name === id).map(([, unit, value]) => ({ unit, value }))),
  );
  invalid.push(...row.parameters.filter(([, unit, value]) => unit === "count" && !validCount(value)).map(([id]) => id));
  assert.deepEqual(invalid, row.errors);
}
console.log(`${fixture.cases.length} binding cases passed`);

const placed = JSON.parse(await readFile(process.argv[3], "utf8"));
const position = new Vector3(...placed.pose.position);
const axis = new Vector3(...placed.pose.axis).normalize();
for (const row of placed.cases) {
  const local = new Vector3(...row.world).sub(position).applyAxisAngle(axis, -placed.pose.angle);
  assert(local.distanceTo(new Vector3(...row.local)) < 1e-12);
  const distance = Math.min(placed.extent[0] / 2 - Math.abs(local.x), placed.extent[1] / 2 - Math.abs(local.y));
  assert(Math.abs(distance - row.edgeDistance) < 1e-12);
}
console.log(`${placed.cases.length} posed stock cases passed`);
