/** 🧭️ Explicit edit mappings retain every real source path and companion. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { editRules, validateUniqueTaxonomy } from "../🟦️.ts";
import { Database } from "bun:sqlite";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const cases = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
const uniqueness = JSON.parse(readFileSync(new URL("./uniqueness.json", import.meta.url), "utf8"));

test("taxonomy uniqueness agrees with independent SQLite constraints", () => {
  for (const sample of uniqueness) {
    const rows = sample.rows.map(([artifact, standard, subset, aggregateVariant, source]: string[]) => ({ artifact, standard, subset, aggregateVariant, source }));
    const db = new Database(":memory:");
    let unique = true;
    try {
      db.run("CREATE TABLE leaf (artifact TEXT, standard TEXT, subset TEXT, variant TEXT, source TEXT UNIQUE, UNIQUE (artifact, standard, subset, variant))");
      const insert = db.prepare("INSERT INTO leaf VALUES (?, ?, ?, ?, ?)");
      try { for (const row of sample.rows) insert.run(...row); } catch { unique = false; }
    } finally { db.close(); }
    expect(unique).toBe(sample.unique);
    expect(validateUniqueTaxonomy({ contractId: "semio.norm.mutation-leaf-taxonomy/v2", schemaVersion: 2, rows } as never)).toBe(unique);
  }
});

test("taxonomy generation tracks its generator and output schema", () => {
  const project = JSON.parse(readFileSync(resolve("🌎️hub/🧩️compositions/📕️norm/📦️packages/🟦️typescript/📋️project.json"), "utf8"));
  const inputs = project.targets["mutation-leaf-taxonomy-generate"].inputs;
  expect(inputs).toContain("{workspaceRoot}/🌎️hub/🧩️compositions/📕️norm/🧪️tests/🔬️rust-package-commands/🟦️.ts");
  expect(inputs).toContain("{workspaceRoot}/✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🧬️schema/🔣️.json");
});

test("real split and multi-path rule tables remain lossless", () => {
  for (const row of cases) {
    const mutations = join(root, row.artifact, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
    const edits = editRules(mutations, process.cwd()).get(row.kind)!;
    expect(edits.map((edit) => edit.path)).toEqual(row.paths);
    expect(edits.every((edit) => edit.source.endsWith(row.source))).toBe(true);
    if (row.kind === "change-member-order") expect(edits[0]).toMatchObject({ rule: "move-item", from: "fromIndex", to: "toIndex" });
    if (row.kind === "change-footing-interface") expect(edits.map((edit) => edit.arguments)).toEqual([[{ argument: "reference", kind: "sibling", value: "baseInterfaceReference" }], [{ argument: "frictionDeg", kind: "sibling", value: "baseInterfaceFrictionDeg" }]]);
  }
});
