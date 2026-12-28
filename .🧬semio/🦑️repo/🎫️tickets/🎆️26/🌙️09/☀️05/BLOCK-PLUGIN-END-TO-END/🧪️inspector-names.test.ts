import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/";
const suffix = "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs";
const fixture = JSON.parse(readFileSync(new URL("./🧫️inspector-names.json", import.meta.url), "utf8"));

test("inspector control labels satisfy the shared accessibility contract", async () => {
 const { controlIsUnnamed } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🛡️limits/🟦️.ts")).href);
 const db = new Database(":memory:");
 try { for (const row of fixture.cases) { const result = controlIsUnnamed({ component: { type: row.type }, accessibility: { label: row.label } }, { component: { type: "treeItem", label: "Row" }, accessibility: {} });
  const oracle = db.query("select length(trim(?)) = 0 as unnamed").get(row.label) as { unnamed: number }; expect(result).toBe(Boolean(oracle.unnamed)); expect(result).toBe(row.unnamed);
 } } finally { db.close(); }
 for (const [dimension, names] of [["◻️2d", ["text_field"]], ["🧊️3d", ["text_field", "readonly_field", "representation_field"]], ["🖐️5d", ["text_field", "readonly_field"]]] as const) {
  const source = readFileSync(resolve(root + dimension + suffix), "utf8");
  for (const name of names) { const section = source.split(`fn ${name}(`)[1]?.split("\n}")[0]; expect(section, `${dimension}/${name}`).toBeDefined(); expect(section, `${dimension}/${name}`).toContain(".try_label(label)"); }
 }
});
