import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/pattern-count/🔣️.json";

test("Ajv admits exactly the pattern counts the fixture admits", () => {
  const validate = new Ajv().compile(fixture.schema);
  for (const row of fixture.cases) expect([row.value, validate(row.value)]).toEqual([row.value, row.admitted]);
  for (const text of fixture.nonFinite) expect(validate(Number(text.replace("inf", "Infinity")))).toBe(false);
});
