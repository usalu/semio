// @vitest-environment node
/** 🗯️ Every refusal a program can report has a sentence in English and German that says what happened and what to do, without
 * its code: a code the sources declare and the table does not name fails here. */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import Ajv from "ajv";
import { expect, test } from "vitest";
import table from "../🔣️.json" with { type: "json" };
import { diagnosticSentenceV1, faultSentenceV1 } from "../🟦️.ts";

const root = fileURLToPath(new URL("../../../../../../../../../../", import.meta.url));
const SOURCES = ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", "🧰️framework/🔨️modules/🧵️job", "✏️s/🔌️plugins/🖨️raster"];

function declared(folder: string, found: Set<string>): Set<string> {
  for (const name of readdirSync(folder)) {
    if (name.startsWith("🧪️") || name === "target" || name === "node_modules") continue;
    const path = join(folder, name);
    if (statSync(path).isDirectory()) declared(path, found);
    else if (name.endsWith(".rs")) for (const match of readFileSync(path, "utf8").matchAll(/(?:FaultCode::new|Fault::from)\("([a-z0-9_.-]+)"\)/g)) found.add(match[1]!);
  }
  return found;
}

test("every declared fault code has a sentence", () => {
  const codes = new Set<string>();
  for (const source of SOURCES) declared(join(root, source), codes);
  expect(codes.size).toBeGreaterThan(300);
  expect([...codes].filter((code) => !Object.hasOwn(table.codes, code)).sort()).toEqual([]);
});

test("every sentence is in both languages and shows no code", () => {
  const validate = new Ajv({ strict: true }).compile({ type: "object", required: ["sentences", "codes"], additionalProperties: false, properties: { sentences: { type: "object", additionalProperties: { type: "object", required: ["en", "de"], additionalProperties: false, properties: { en: { type: "string", pattern: "[.]$" }, de: { type: "string", pattern: "[.]$" } } } }, codes: { type: "object", additionalProperties: { type: "string" } } } });
  expect(validate(table), JSON.stringify(validate.errors)).toBe(true);
  for (const [code, key] of Object.entries(table.codes)) {
    expect(Object.hasOwn(table.sentences, key), code).toBe(true);
    for (const locale of ["en", "de"] as const) expect(faultSentenceV1(code, locale)).not.toContain(code);
  }
  expect(faultSentenceV1("never.declared", "de")).toBe(table.sentences.internal.de);
});

test("a service capacity diagnostic has a localized actionable sentence", () => {
  const diagnostic = { code: "inference.capacity", message: "capacity refused" };
  expect(diagnosticSentenceV1(diagnostic, "en")).toBe("The service is busy. Try again shortly.");
  expect(diagnosticSentenceV1(diagnostic, "de")).toBe("Der Dienst ist ausgelastet. Versuchen Sie es in Kürze erneut.");
  expect(diagnosticSentenceV1({ ...diagnostic, code: "plugin.example" }, "de")).toBe(diagnostic.message);
});
