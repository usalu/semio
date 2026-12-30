import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { Vector3 } from "three";

const cases = await Bun.file(`${import.meta.dir}/aperture-area-safe.fixture.json`).json();
const point = { type: "array", items: { type: "number" }, minItems: 3, maxItems: 3 };
const schema = { type: "array", minItems: 4, items: { type: "object", additionalProperties: false, required: ["name", "points", "area"], properties: { name: { type: "string" }, points: { type: "array", minItems: 3, items: point }, area: { type: "number", exclusiveMinimum: 0 } } } };
assert(new Ajv().validate(schema, cases));
for (const row of cases) {
  const points = row.points.map((p: [number, number, number]) => new Vector3(...p));
  const origin = points[0];
  const sum = new Vector3();
  for (let i = 1; i + 1 < points.length; i++) sum.add(points[i].clone().sub(origin).cross(points[i + 1].clone().sub(origin)));
  assert(Math.abs(sum.length() / 2 - row.area) < 1e-10, row.name);
}
assert.equal(Math.fround(100000000), Math.fround(100000001));
console.log(JSON.stringify({ cases: cases.length, oracle: "Ajv and Three.js", float32OriginCollapse: true }));
