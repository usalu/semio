import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
const root = import.meta.dirname;
const read = (path: string) => readFileSync(join(root, path));
test("empty hover produces no marks and skips source visits", () => {
  const {cases} = JSON.parse(read("bim-plan-empty-hover.vectors.json").toString());
  const db = new Database(":memory:");
  try {
    for (const c of cases) {
      let visits = 0;
      const output = c.hovered.length === 0 ? [] : [...c.regions, ...c.lines].filter((id: string) => { visits++; return c.hovered.includes(id) && !c.selected.includes(id); });
      const rows = db.query("SELECT value FROM json_each(?1) WHERE value IN (SELECT value FROM json_each(?2)) AND value NOT IN (SELECT value FROM json_each(?3))").all(JSON.stringify([...c.regions,...c.lines]),JSON.stringify(c.hovered),JSON.stringify(c.selected)) as {value:string}[];
      expect(output).toEqual(rows.map(row => row.value));
      expect(output).toEqual(c.expected);
      if (!c.hovered.length) expect(visits).toBe(0);
    }
  } finally { db.close(); }
});
test("both Plan reviews insert only the early return and parse as Rust", async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const objects = join(root, "🗑️generated", "sheet-objects");
  for (const review of ["bim-plan-empty-hover-review.json", "bim-plan-empty-hover-frozen-review.json"]) {
    const row = JSON.parse(read(review).toString()).changes[0];
    const before = readFileSync(join(objects, row.before), "utf8");
    const after = readFileSync(join(objects, row.after), "utf8");
    expect(Bun.SHA256.hash(before, "hex")).toBe(row.before);
    expect(Bun.SHA256.hash(after, "hex")).toBe(row.after);
    const anchor = "fn hover_marks(plan: &PlanLinework, selected: &[String], hovered: &[String], medium: Medium) -> Vec<DslValue> {\n";
    expect(before.split(anchor)).toHaveLength(2);
    expect(after).toBe(before.replace(anchor, anchor + "    if hovered.is_empty() { return Vec::new(); }\n"));
    const tree = parser.parse(after);
    expect(tree.rootNode.hasError()).toBe(false);
    tree.delete();
  }
  parser.delete();
});
