import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { difference, isEqual, pick } from "lodash";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/🔏️widget-ownership.json", import.meta.url), "utf8"));
const ownerFields = ["controller", "widget", "region"];
const text = { type: "string", minLength: 1 };
const target = { type: "object", required: [...ownerFields, "value"], properties: Object.fromEntries([...ownerFields, "value"].map(field => [field, text])) };
const schema = {
  type: "object",
  required: ["block", "field", "first", "replacement", "draft", "fresh", "cases"],
  properties: { block: text, field: text, first: target, replacement: target, draft: text, fresh: text, cases: { type: "array", uniqueItems: true, minItems: 3, maxItems: 3, items: { enum: ownerFields } } },
};
assert(new Ajv().validate(schema, fixture));
assert.deepEqual(difference(ownerFields, fixture.cases), []);
for (const field of fixture.cases) {
  const prior = pick(fixture.first, ownerFields);
  const next = { ...prior, [field]: fixture.replacement[field] };
  assert(!isEqual(next, prior));
  const inputs = [
    { owner: prior, value: fixture.draft },
    { owner: next, value: fixture.fresh },
  ];
  assert.deepEqual(inputs.filter(({ owner }) => isEqual(owner, next)).map(({ value }) => value), [fixture.fresh]);
}
console.log("A replacement controller, widget or region accepts only its own field input.");
