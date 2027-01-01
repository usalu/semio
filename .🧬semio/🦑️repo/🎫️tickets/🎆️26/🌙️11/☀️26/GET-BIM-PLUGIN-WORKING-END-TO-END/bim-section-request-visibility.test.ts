import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const root = import.meta.dirname, objects = join(root, "🗑️generated", "sheet-objects");
const read = (p: string) => readFileSync(join(root, p));

test("visibility projection agrees with SQLite and ignores navigation history", () => {
  const fixture = JSON.parse(read("bim-section-request-visibility.vectors.json").toString());
  const input = { ...fixture.visibility, ...fixture.ignored };
  const fields = ["hidden_elements", "isolated_elements", "selected_options", "workset_visibility"];
  const projected = Object.fromEntries(fields.map((field) => [field, input[field]]));
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT json_object('hidden_elements',json_extract(?1,'$.hidden_elements'),'isolated_elements',json_extract(?1,'$.isolated_elements'),'selected_options',json_extract(?1,'$.selected_options'),'workset_visibility',json_extract(?1,'$.workset_visibility')) AS value").get(JSON.stringify(input)) as { value: string };
    expect(projected).toEqual(JSON.parse(oracle.value));
    expect(projected).toEqual(fixture.visibility);
  } finally { db.close(); }
});

test("additive object is pinned, parses, and changes only the request configuration projection", async () => {
  const exact = read("🗑️generated/bim-keyboard-and-grid-cell-followup-exact.json");
  expect(Bun.SHA256.hash(exact, "hex")).toBe("10d2263c5700e2efb1f1418fd7d56e0ae014fb0922b4bd9d3bf65369e9974f31");
  const row = JSON.parse(read("bim-section-request-visibility-review.json").toString()).changes[0];
  expect(JSON.parse(exact.toString()).changes.find((r: any) => r.path === row.path).after).toBe(row.before);
  const before = readFileSync(join(objects, row.before), "utf8"), after = readFileSync(join(objects, row.after), "utf8");
  expect(Bun.SHA256.hash(before, "hex")).toBe(row.before);
  expect(Bun.SHA256.hash(after, "hex")).toBe(row.after);
  const old = "window: window.to_string(), revision, view: view.to_string(), config: config.clone(), key, generation, cancelled: Default::default(),";
  const replacement = "window: window.to_string(), revision, view: view.to_string(), config: SectionConfig {\n                hidden_elements: config.hidden_elements.clone(), isolated_elements: config.isolated_elements.clone(),\n                selected_options: config.selected_options.clone(), workset_visibility: config.workset_visibility.clone(),\n                ..Default::default()\n            }, key, generation, cancelled: Default::default(),";
  expect(before.split(old)).toHaveLength(2);
  expect(after).toBe(before.replace(old, replacement));
  expect((after.match(/request\.config/g) ?? [])).toHaveLength(1);
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const tree = parser.parse(after);
  expect(tree.rootNode.hasError()).toBe(false);
  tree.delete(); parser.delete();
});
