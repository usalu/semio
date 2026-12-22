import { describe, expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/signatures.schema.json";
import cases from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🧪️tests/signature-cases.json";
import catalog from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🔣️.json";
import required from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/🧪️tests/required-signatures.json";
import signatures from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/signatures.json";
import labels from "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🎛️functions/signature-labels.json";
import { formulaSignature, signatureLabel } from "./formula-signature";

describe("formula argument hints", () => {
  for (const row of cases) test(row.formula + " at " + row.caret, () => {
    const result = formulaSignature(row.formula, row.caret, signatures);
    expect(result?.name ?? null).toBe(row.name);
    if (row.name) expect(result?.argument).toBe(row.argument);
  });
  test("catalog follows the shared schema", () => {
    expect(new Ajv2020().compile(schema)(signatures)).toBe(true);
  });
  test("common signatures preserve argument order and optionality", () => {
    for (const [name, parameters] of Object.entries(required)) expect((signatures as Record<string, string[]>)[name]).toEqual(parameters);
  });
  test("German localization preserves optional and repeat notation", () => {
    expect(signatureLabel("[number2]…", labels)).toBe("[Zahl2]…");
  });
  test("German labels cover each argument", () => {
    for (const parameters of Object.values(signatures)) for (const parameter of parameters) expect(Object.keys(labels)).toContain(parameter.replace(/[\[\]…]/g, ""));
  });
  test("advertised functions occur in scalar or shaped dispatch", async () => {
    const base = "../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/";
    const scalar = await Bun.file(new URL(base + "🦀️.rs", import.meta.url)).text();
    const shaped = await Bun.file(new URL(base + "📋️array-calculation/shape.rs", import.meta.url)).text();
    const start = scalar.indexOf("    fn call(");
    const end = scalar.indexOf("\n    fn ", start + 1);
    expect(start).toBeGreaterThanOrEqual(0);
    expect(end).toBeGreaterThan(start);
    const collect = (source: string, expression: RegExp) => {
      const names = new Set<string>();
      for (const match of source.matchAll(expression)) for (const name of match[1].matchAll(/"([A-Z][A-Z0-9.]*)"/g)) names.add(name[1]);
      return names;
    };
    const names = collect(scalar.slice(start, end), /((?:"[A-Z][A-Z0-9.]*"\s*\|\s*)*"[A-Z][A-Z0-9.]*")\s*=>/g);
    const shapedNames = collect(shaped, /\(((?:"[A-Z][A-Z0-9.]*"\s*\|\s*)*"[A-Z][A-Z0-9.]*")\s*,[^\n]*?\)\s*=>/g);
    const marker = /pub\(super\) fn supported\(name: &str\) -> bool\s*\{\s*matches!\(name,([^)]*)\)/.exec(shaped);
    expect(marker).not.toBeNull();
    const supported = new Set(Array.from(marker![1].matchAll(/"([A-Z][A-Z0-9.]*)"/g), match => match[1]));
    for (const name of shapedNames) if (supported.has(name)) names.add(name);
    expect(Object.keys(catalog).filter(name => !names.has(name)).sort()).toEqual([]);
  });
  test("every advertised function has a signature", () => {
    expect(Object.keys(signatures).sort()).toEqual(Object.keys(catalog).sort());
    for (const name of ["PI", "TRUE", "FALSE", "NA"]) expect((signatures as Record<string, string[]>)[name]).toEqual([]);
  });
  test("every signature belongs to the evaluator registry", () => {
    for (const name of Object.keys(signatures)) expect(Object.keys(catalog)).toContain(name);
  });
});
