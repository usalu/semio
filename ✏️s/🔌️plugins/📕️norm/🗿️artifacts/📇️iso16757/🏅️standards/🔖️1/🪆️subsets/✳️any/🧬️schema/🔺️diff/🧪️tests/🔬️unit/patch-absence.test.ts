/** 🫥️ A patch reads a missing nullable field as unchanged; a clearing wrapper without its value is refused, never read as a clear. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import diffSchema from "../../🔣️.json";
import snapshotSchema from "../../../📸️snapshot/🔣️.json";
import * as readers from "../../🟦️.ts";
import cases from "./patch-absence.json";

const ajv = semioSchemaAjvV1({ strict: false });
ajv.addSchema(snapshotSchema).addSchema(diffSchema);
const valid = (type: string, value: unknown) => ajv.validate({ $ref: `${diffSchema.$id}#/$defs/${type}` }, value);
const read = (type: string, value: unknown) => (readers as unknown as Record<string, (value: unknown, at: string) => object>)[`parse${type}`]!(value, "$");

test("a missing nullable patch field means unchanged", () => {
  for (const { type, value } of cases.unchanged) {
    expect(valid(type, value), type).toBe(true);
    for (const [key, field] of Object.entries(read(type, value))) expect(field, `${type}.${key}`).toEqual(key === "variantType5" ? [] : null);
  }
});

test("a clearing wrapper without its value is refused", () => {
  for (const { type, value } of cases.refused) {
    expect(valid(type, value), `${type} ${JSON.stringify(value)}`).toBe(false);
    expect(() => read(type, value), type).toThrow();
  }
});

test("every committed diff validates and is read", () => {
  const fixtures = join(import.meta.dir, "../../../../🧪️tests/🧫️fixtures/🧬️mutations");
  const files = readdirSync(fixtures, { recursive: true, encoding: "utf8" }).filter((path) => path.endsWith("🔣️.diff.json"));
  expect(files.length).toBeGreaterThan(20);
  for (const file of files) {
    const diff = JSON.parse(readFileSync(join(fixtures, file), "utf8"));
    expect(ajv.validate(diffSchema.$id, diff), `${file} ${JSON.stringify(ajv.errors)}`).toBe(true);
    expect(() => read("Iso16757Diff", diff), file).not.toThrow();
  }
});
