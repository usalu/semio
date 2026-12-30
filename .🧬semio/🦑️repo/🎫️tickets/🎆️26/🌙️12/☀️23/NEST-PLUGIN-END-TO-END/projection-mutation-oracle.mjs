import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import Ajv from "ajv";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/", import.meta.url);
const read = path => JSON.parse(readFileSync(new URL(path, root)));

test("projection fixture validates and overwrites only projection fields", () => {
  const fixture = read("🧪️tests/🧫️fixtures/🔣️.json").cases.find(c => c.id === "set-projection");
  const schema = read("🧬️schema/🧬️mutations/🆕️set-projection/🧬️schema/🔣️.json");
  const valid = new Ajv().compile(schema);
  assert.equal(valid(fixture.mutation.SetProjection), true, JSON.stringify(valid.errors));
  assert.deepEqual({ ...fixture.before, ...fixture.mutation.SetProjection }, fixture.after);
  assert.deepEqual({ ...fixture.after, ...Object.fromEntries(Object.keys(fixture.mutation.SetProjection).map(k => [k, fixture.before[k]])) }, fixture.before);
});

test("linear grab fixture validates and preserves the captured distances", () => {
  const fixture = read("🧪️tests/🧫️fixtures/🔣️.json").cases.find(c => c.id === "linear-grab");
  const schema = read("🧬️schema/🧬️mutations/✋️set-gesture/🧬️schema/🔣️.json");
  const valid = new Ajv().compile(schema);
  assert.equal(valid(fixture.mutation.SetGesture), true, JSON.stringify(valid.errors));
  assert.deepEqual({ ...fixture.before, ...fixture.mutation.SetGesture }, fixture.after);
  assert.deepEqual(fixture.after.dragLinearDistances, [7]);
  const { dragLinearDistances, ...missing } = fixture.mutation.SetGesture;
  assert.equal(valid(missing), false);
  assert.equal(valid({ ...fixture.mutation.SetGesture, dragLinearDistances: ["7"] }), false);
});
