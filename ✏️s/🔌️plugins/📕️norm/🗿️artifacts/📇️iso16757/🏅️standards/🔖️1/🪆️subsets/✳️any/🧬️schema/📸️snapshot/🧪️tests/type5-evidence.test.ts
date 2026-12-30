/** 🖼️ Type 5 evidence states its recognition explicitly: null is read, a missing member is refused, as in the JSON Schema oracle. */
import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../🔣️.json";
import { parseType5Evidence } from "../🟦️.ts";
import cases from "./type5-evidence.json";

test("type 5 evidence requires an explicit recognition", () => {
  const oracle = semioSchemaAjvV1({ strict: true, allErrors: true }).addSchema(schema).getSchema(`${schema.$id}#/$defs/Type5Evidence`)!;
  for (const value of cases.accepted) {
    expect(oracle(value)).toBe(true);
    expect(parseType5Evidence(value)).toEqual(value as ReturnType<typeof parseType5Evidence>);
  }
  for (const value of cases.refused) {
    expect(oracle(value)).toBe(false);
    expect(() => parseType5Evidence(value)).toThrow();
  }
});
