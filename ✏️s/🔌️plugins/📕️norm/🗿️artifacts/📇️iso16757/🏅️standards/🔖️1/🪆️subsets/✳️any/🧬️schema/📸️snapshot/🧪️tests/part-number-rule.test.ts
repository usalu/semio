/** 🧾️ Part number rule variants agree with the JSON Schema oracle. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { parsePartNumberRule } from "../🟦️.ts";

test("part number rule wire variants match the schema", () => {
  const schema = JSON.parse(readFileSync(new URL("../🔣️.json", import.meta.url), "utf8"));
  const oracle = semioSchemaAjvV1({ strict: true, allErrors: true }).addSchema(schema).getSchema(`${schema.$id}#/$defs/PartNumberRule`)!;
  const cases = JSON.parse(readFileSync(new URL("./part-number-rule.json", import.meta.url), "utf8"));
  for (const value of cases) {
    expect(oracle(value)).toBe(true);
    expect(parsePartNumberRule(value)).toEqual(value);
  }
  for (const value of [{ kind: "table", rows: [], output_column: "x" }, { kind: "script", function_id: "x", source: "x" }]) {
    expect(oracle(value)).toBe(false);
    expect(() => parsePartNumberRule(value)).toThrow();
  }
});
