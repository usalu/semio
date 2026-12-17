import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "../../../🧪️tests/🧫️fixtures/capability-enumeration.json" with { type: "json" };

test("blank search fixture agrees with the JSON Schema whitespace oracle", () => {
  const blank = new Ajv().compile({ type: "string", pattern: "^\\s*$" });
  for (const row of cases) expect(blank(row.query)).toBe(row.enumerates);
});
