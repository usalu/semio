/** 🚧️ One refusal per kind of schema limit: Ajv and the reader accept the value, and both refuse it once the limit is broken. The Rust decoders run the same table. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import diff from "../🔺️diff/🔣️.json";
import { parseIso16757SelectionConstraintsRemoved } from "../🔺️diff/🟦️.ts";
import remove from "../🧬️mutations/🔓️remove-selection-constraint/🧬️schema/🔣️.json";
import { parseRemoveSelectionConstraint } from "../🧬️mutations/🔓️remove-selection-constraint/🧬️schema/🟦️.ts";
import snapshot from "../📸️snapshot/🔣️.json";
import { parseBoundingBox, parseCatalogueUnit, parseDimensionSignature, parseRecognitionAssessment, parseScriptLimits } from "../📸️snapshot/🟦️.ts";
import cases from "./limits.json";

const units: Record<string, { $id: string }> = { snapshot, diff, "remove-selection-constraint": remove };
const readers: Record<string, (value: unknown) => unknown> = {
  RecognitionAssessment: value => parseRecognitionAssessment(value),
  RemoveSelectionConstraint: value => parseRemoveSelectionConstraint(value),
  Iso16757SelectionConstraintsRemoved: value => parseIso16757SelectionConstraintsRemoved(value),
  ScriptLimits: value => parseScriptLimits(value),
  DimensionSignature: value => parseDimensionSignature(value),
  BoundingBox: value => parseBoundingBox(value),
};
const ajv = new Ajv({ strict: false, validateFormats: false });
for (const unit of Object.values(units)) ajv.addSchema(unit);

for (const entry of cases) {
  test(`limits: ${entry.keyword} on ${entry.type}.${entry.member}`, () => {
    const pointer = entry.unit === "remove-selection-constraint" ? "" : `#/$defs/${entry.type}`;
    const admits = ajv.compile({ $ref: `${units[entry.unit]!.$id}${pointer}` });
    const broken = { ...entry.value, [entry.member]: entry.refused };
    expect(admits(entry.value), JSON.stringify(admits.errors)).toBe(true);
    expect(readers[entry.type]!(entry.value)).toEqual(entry.value);
    expect(admits(broken)).toBe(false);
    expect(admits.errors!.map(error => error.keyword)).toEqual([entry.keyword]);
    expect(() => readers[entry.type]!(broken)).toThrow();
  });
}

test("limits: a factor to SI of zero or less breaks the schema, is still read and is left to the unit check", () => {
  const admits = ajv.compile({ $ref: `${units.snapshot!.$id}#/$defs/CatalogueUnit` });
  const unit = (siFactor: number) => ({ symbol: "mm", dimension: { length: 1, mass: 0, time: 0, temperature: 0 }, siFactor });
  expect(admits(unit(0.001))).toBe(true);
  for (const siFactor of [0, -1]) {
    expect(admits(unit(siFactor))).toBe(false);
    expect(admits.errors!.map(error => error.keyword)).toEqual(["exclusiveMinimum"]);
    expect(parseCatalogueUnit(unit(siFactor))).toEqual(unit(siFactor));
  }
});

test("limits: every kind of limit the schemas use has a case", () => {
  const kinds = ["pattern", "minLength", "maxLength", "minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum", "multipleOf", "minItems", "maxItems", "uniqueItems", "minProperties", "maxProperties"];
  const used = new Set<string>();
  const visit = (node: unknown): void => {
    if (node === null || typeof node !== "object") return;
    for (const [key, value] of Object.entries(node)) {
      if (kinds.includes(key) && typeof value !== "object") used.add(key);
      visit(value);
    }
  };
  const walk = (folder: string): void => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      if (entry.isDirectory()) { if (!["🧪️tests", "node_modules"].includes(entry.name)) walk(join(folder, entry.name)); }
      else if (entry.name === "🔣️.json") visit(JSON.parse(readFileSync(join(folder, entry.name), "utf8")));
    }
  };
  walk(join(import.meta.dir, ".."));
  const covered: string[] = [...cases.map(entry => entry.keyword), "exclusiveMinimum"];
  expect([...used].filter(kind => !covered.includes(kind))).toEqual([]);
});
