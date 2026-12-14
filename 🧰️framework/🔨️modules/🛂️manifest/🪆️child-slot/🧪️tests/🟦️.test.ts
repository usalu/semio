import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("signed child slot declarations carry no child identity", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate([])).toBe(false);
  expect(validate(fixture.declared)).toBe(true);
  for (const invalid of fixture.invalid) expect(validate(invalid)).toBe(false);
});
