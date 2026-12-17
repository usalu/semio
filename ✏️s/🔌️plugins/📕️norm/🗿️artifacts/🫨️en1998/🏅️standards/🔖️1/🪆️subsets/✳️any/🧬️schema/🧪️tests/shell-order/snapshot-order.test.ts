/** 🧪️ Checks shell evidence survives the existing snapshot reader and schema in owned order. */
import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../../📸️snapshot/🔣️.json" with { type: "json" };
import { parseEn1998Snapshot } from "../../📸️snapshot/🟦️.ts";
import document from "../../../🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json" with { type: "json" };
import shells from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/tank-shell.json" with { type: "json" };

test("snapshot shell records retain their content and authored field order", () => {
  const value = { ...document, tankShellAssessments: shells };
  const validate = semioSchemaAjvV1({ strict: false }).compile(schema);
  expect(validate(value)).toBe(true);
  const parsed = parseEn1998Snapshot(value);
  expect(parsed).toEqual(value);
  expect(parsed.tankShellAssessments).toEqual(shells);
  expect(Object.keys(parsed)).toEqual(Object.keys(schema.properties));
});
