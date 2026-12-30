import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { Vector2 } from "three";

const sample = { type: "array", minItems: 2, maxItems: 2, items: { type: "number" } };
const samples = (size) => ({ type: "array", minItems: size, maxItems: size, items: sample });
const positiveId = { type: "integer", minimum: 1 };
const exact = (properties) => ({ type: "object", properties, additionalProperties: false, required: Object.keys(properties) });
const schema = exact({
  contacts: exact({ pen: positiveId, touch: positiveId, secondTouch: positiveId }),
  positions: exact({ pen: samples(3), touch: samples(2), secondTouch: samples(2) }),
  expected: exact({ penFirstCommits: { const: 1 }, touchFirstCommits: { const: 1 }, cancelCommits: { const: 0 }, pinchScale: { type: "number", minimum: 1 } }),
});
const fixture = JSON.parse(readFileSync(process.argv[2], "utf8"));
const validate = new Ajv().compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
assert.equal(new Set(Object.values(fixture.contacts)).size, 3);
const { pen, touch, secondTouch } = fixture.positions;
const vector = (start) => new Vector2(...start);
const distance = (a, b) => vector(a).distanceTo(vector(b));
assert.equal(distance(touch[0], secondTouch[1]) / distance(touch[0], secondTouch[0]), fixture.expected.pinchScale);
assert.ok(distance(pen[0], pen[2]) < distance(pen[0], touch[1]));
console.log("AJV fixture and independent Three.js camera geometry passed");
