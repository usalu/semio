/** 🧪️ Checks filtered manifest validation against shared cases and Ajv exact-set validation. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import Ajv from "ajv";
import { scopeManifest } from "./🧰️manifest-scope";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { manifestStylesIssues } = await import(pathToFileURL(join(root, "🔨️modules/🗂️catalog/🎭️styles/🟦️.ts")).href);
const fixture = JSON.parse(readFileSync(new URL("./🧫️manifest-scope.json", import.meta.url), "utf8"));
for (const test of fixture.cases) {
  const available = new Map<string, readonly string[]>(Object.entries(fixture.available));
  const scoped = scopeManifest({ entries: fixture.entries }, available, test.assets, test.styles);
  const actual = manifestStylesIssues(scoped.manifest, scoped.available).map((issue: { path: string }) => scoped.manifest.entries[Number(/entries\[(\d+)\]/u.exec(issue.path)![1])].id);
  assert.deepEqual(actual, test.issues, test.name);
  const ajv = new Ajv();
  const independentlyInvalid = scoped.manifest.entries.filter((entry: { id: string; styles: string[] }) => {
    const expected = [...new Set(["realistic", ...(scoped.available.get(entry.id) ?? [])])];
    return !ajv.validate({ type: "array", items: { enum: expected }, minItems: expected.length, maxItems: expected.length, uniqueItems: true }, entry.styles);
  }).map((entry: { id: string }) => entry.id);
  assert.deepEqual(independentlyInvalid, test.issues, `${test.name} (Ajv)`);
}
console.log(`${fixture.cases.length} manifest scope cases passed with validator and Ajv`);
