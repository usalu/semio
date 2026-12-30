/**
 * 🔗️ Referential-integrity law over every committed `✅apply` mutation vector of the norm families: each id a mutation
 * references resolves to a row of the vector's own `before` document (or to a row the mutation itself inserts), and an
 * applied mutation changes its document. A vector that points at an id no document holds is a silent no-op or a refusal
 * in a demo; a vector whose `after` equals its `before` demonstrates nothing.
 *
 * Catalogue keys (`entryId`, din4108's material ids and iso16757's script `functionId`) name rows of a standard's published catalogue or a function of its script language, not of the document, and are exempt. Every family with vectors is covered; the Rust mirror is `mutation_demo_case_failures` of the store test support.
 *
 * @see ../../🗿️artifacts — the families whose `🧪️tests/🧫️fixtures/🧬️mutations/<leaf>/✅apply` vectors this law reads.
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { describe, expect, runLaws, test } from "../🧰️law-harness/🟦️.ts";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const vectors = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations";
const artifacts = join(dirname(fileURLToPath(import.meta.url)), "../../🗿️artifacts");
const catalogueKeys: Record<string, string[]> = { "🧱️din4108": ["materialId", "newMaterialId"], "📇️iso16757": ["functionId"] };
const families = readdirSync(artifacts).filter((name) => existsSync(join(artifacts, name, vectors))).sort();

type Json = null | boolean | number | string | Json[] | { [key: string]: Json };
const read = (path: string): Json => JSON.parse(readFileSync(path, "utf8")) as Json;

/** 🧷️ Every string under an `id` key at any depth of a document. */
function rowIds(value: Json, found: Set<string> = new Set()): Set<string> {
  if (Array.isArray(value)) value.forEach((item) => rowIds(item, found));
  else if (value !== null && typeof value === "object") {
    for (const [key, child] of Object.entries(value)) {
      if (key === "id" && typeof child === "string") found.add(child);
      else rowIds(child, found);
    }
  }
  return found;
}

/** 🔗️ The ids a mutation points at: a top-level `id` and every `…Id` string; a nested `id` is the row's own new identity; `newX` over a root property of the document assigns a value. */
function references(value: Json, rootKeys: Set<string>, catalogue: Set<string>, depth = 0, found: [string, string][] = [], introduced: Set<string> = new Set()): { found: [string, string][]; introduced: Set<string> } {
  if (Array.isArray(value)) value.forEach((item) => references(item, rootKeys, catalogue, depth + 1, found, introduced));
  else if (value !== null && typeof value === "object") {
    for (const [key, child] of Object.entries(value)) {
      if (typeof child !== "string") references(child, rootKeys, catalogue, depth + 1, found, introduced);
      else if (key === "id" && depth === 0) found.push([key, child]);
      else if (key === "id") introduced.add(child);
      else if (key.endsWith("Id") && !catalogue.has(key)) {
        const property = key.toLowerCase().startsWith("new") ? key.slice(3).toLowerCase() : undefined;
        if (property === undefined || (property !== "id" && !rootKeys.has(property))) found.push([key, child]);
      }
    }
  }
  return { found, introduced };
}

for (const family of families) {
  const root = join(artifacts, family, vectors);
  describe(`${family} mutation vectors`, () => {
    for (const leaf of existsSync(root) ? readdirSync(root).sort() : []) {
      const directory = join(root, leaf, "✅apply");
      if (!existsSync(directory) || (read(join(directory, "🔣️.outcome.json")) as { status: string }).status !== "applied") continue;
      test(`${leaf} references only rows of its document and changes it`, () => {
        const before = read(join(directory, "🔣️.before.json")) as { [key: string]: Json };
        const mutation = read(join(directory, "🔣️.mutation.json")) as { [key: string]: Json };
        const known = rowIds(before);
        const { found, introduced } = references(Object.fromEntries(Object.entries(mutation).filter(([key]) => key !== "mutation")), new Set(Object.keys(before).map((key) => key.toLowerCase())), new Set(["entryId", ...(catalogueKeys[family] ?? [])]));
        const dangling = found.filter(([, id]) => id !== "" && !known.has(id) && !introduced.has(id));
        expect(dangling, `ids of ${leaf} that no row of its before document holds`).toEqual([]);
        expect(read(join(directory, "🔣️.after.json"))).not.toEqual(before);
      });
    }
  });
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "applied-vector-references-existing-rows": { subject: () => runLaws([]) },
  },
});
