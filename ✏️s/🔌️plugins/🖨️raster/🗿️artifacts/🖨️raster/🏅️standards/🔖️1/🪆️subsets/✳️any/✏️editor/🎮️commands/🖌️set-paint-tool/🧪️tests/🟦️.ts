//! 🧪️ The dithering rows against Ajv: a value is taken exactly when it is a boolean or one of the select's two options.
import Ajv from "ajv";
import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️.json";

test("the dithering control accepts its own options", () => {
  const accepted = new Ajv().compile({ anyOf: [{ type: "boolean" }, { enum: ["on", "off"] }] });
  for (const { value, expected } of fixture.cases) expect(accepted(value), String(value)).toBe(expected !== null);
});
