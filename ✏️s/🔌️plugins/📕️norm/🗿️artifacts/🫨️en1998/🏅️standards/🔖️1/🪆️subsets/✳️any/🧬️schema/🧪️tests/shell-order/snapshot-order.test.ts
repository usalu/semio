/** 🧪️ Checks shell evidence survives the existing snapshot reader and schema in owned order. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../../📸️snapshot/🔣️.json" with { type: "json" };
import { parseEn1998Snapshot } from "../../📸️snapshot/🟦️.ts";
import document from "../../../🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json" with { type: "json" };
import shells from "../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/tank-shell.json" with { type: "json" };

test("snapshot shell records retain their content and authored field order", () => {
  const value = { ...document, tankShellAssessments: shells, statedZeros: [{ path: "site.aGr", reason: "National zone map" }] };
  const validate = semioSchemaAjvV1({ strict: false }).compile(schema);
  expect(validate(value)).toBe(true);
  const parsed = parseEn1998Snapshot(value);
  expect(parsed).toEqual(value);
  expect(parsed.tankShellAssessments).toEqual(shells);
  expect(Object.keys(parsed)).toEqual(Object.keys(schema.properties));
});

test("every outcome document has the members of the schema; only numbers may lie outside their range", () => {
  const validate = semioSchemaAjvV1({ strict: false, allErrors: true }).compile(schema);
  const folder = `${import.meta.dir}/../../../🧪️tests/🧫️fixtures/🚦️check-outcome`;
  const names = readdirSync(folder);
  const wrong = names.flatMap((name) => {
    validate(JSON.parse(readFileSync(`${folder}/${name}/🔣️.json`, "utf8")));
    return (validate.errors ?? []).filter((error) => !["minimum", "maximum", "exclusiveMinimum"].includes(error.keyword)).map((error) => `${name}${error.instancePath}: ${error.message}`);
  });
  expect(names.length).toBeGreaterThan(0);
  expect(wrong).toEqual([]);
});
