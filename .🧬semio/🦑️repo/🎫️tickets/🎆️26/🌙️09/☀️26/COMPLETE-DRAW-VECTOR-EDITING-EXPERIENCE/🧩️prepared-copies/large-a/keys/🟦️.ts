/** 🧪️ The shared key scan cases, checked against a native count of the described tree. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔑️keys/🔣️.json";

test("key scan cases are schema valid", () => {
  expect(new Ajv({ strict: false }).validate(schema, fixture)).toBe(true);
});

for (const row of fixture.cases) test(`the described tree of ${row.name} holds its layers`, () => {
  const roots = Array.from({ length: row.roots }, () => ({ children: Array.from({ length: row.children }, () => ({ children: [] })) }));
  expect(roots.reduce((sum, root) => sum + 1 + root.children.length, 0)).toBe(row.layers);
  expect(row.edited).toBeLessThan(row.roots);
});
