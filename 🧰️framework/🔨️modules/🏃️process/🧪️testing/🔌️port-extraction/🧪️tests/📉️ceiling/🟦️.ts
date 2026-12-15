import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import ceiling from "./🔣️.json" with { type: "json" };
import schema from "./schema.json" with { type: "json" };

/** 📉️ Ratchet over every test below the framework root that evaluates product function text (a `new Function` call): each file has a ceiling of such uses in `🔣️.json`, a new file or a higher count is refused, and a lower count must lower the ceiling, so the list only shrinks; the replacement is `extractPortedFunctionV1`. */
function textExtractionUsesV1(): Record<string, number> {
  const root = fileURLToPath(new URL("../../../../../../", import.meta.url));
  const skipped = new Set(["node_modules", "target", ".cache", "🗑️generated", "dist"]);
  const found: Record<string, number> = {};
  const walk = (folder: string, relative: string): void => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const next = relative === "" ? entry.name : relative + "/" + entry.name;
      if (entry.isDirectory()) { if (!skipped.has(entry.name)) walk(folder + "/" + entry.name, next); continue; }
      if (!/\.(ts|mjs|js)$/u.test(entry.name) || !/🧪️tests|🧪️\.ts|\.test\./u.test(next)) continue;
      const count = (readFileSync(folder + "/" + entry.name, "utf8").match(/new Function\(/gu) ?? []).length;
      if (count > 0) found[next] = count;
    }
  };
  walk(root.replace(/\/$/u, ""), "");
  return found;
}

test("the text-extraction ceiling file matches its schema under Ajv and the repository validator", () => {
  expect(new Ajv({ strict: true }).validate(schema, ceiling)).toBe(true);
  expect(validateJsonSchemaSubset(schema, ceiling)).toEqual([]);
});

test("no test adds `new Function` evaluation of product text and every migrated file lowers its ceiling", () => {
  const actual = textExtractionUsesV1(), allowed = ceiling.ceilings as Record<string, number>;
  const added = Object.keys(actual).filter(path => !(path in allowed) || actual[path]! > allowed[path]!);
  const slack = Object.keys(allowed).filter(path => (actual[path] ?? 0) < allowed[path]!).map(path => path + " -> " + (actual[path] ?? 0));
  expect({ added, slack }).toEqual({ added: [], slack: [] });
});
