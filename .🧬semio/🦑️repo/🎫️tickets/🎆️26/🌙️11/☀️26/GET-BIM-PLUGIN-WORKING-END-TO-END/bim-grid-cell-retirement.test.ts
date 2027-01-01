import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const root = import.meta.dirname, objects = join(root, "🗑️generated", "sheet-objects");
const exact = readFileSync(join(root, "🗑️generated", "section-paid-retirement-followup-exact.json"));
const rows = JSON.parse(readFileSync(join(root, "bim-grid-cell-retirement-review.json"), "utf8")).changes;

test("ordered admission leaves denial unchanged and admits one payload per turn", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE cells (x INTEGER, y INTEGER, payload TEXT, PRIMARY KEY(x,y))");
    const fixture = JSON.parse(readFileSync(join(objects, rows[2].after), "utf8"));
    for (const [index, bounds] of fixture.bounds.entries()) db.run("INSERT INTO cells VALUES (?, ?, ?)", [Math.floor(bounds[0]), Math.floor(bounds[1]), JSON.stringify([index])]);
    expect(fixture.deniedMaximumItems).toBe(0);
    expect(db.query("SELECT x,y FROM cells ORDER BY x,y").all().map((cell: any) => [cell.x,cell.y])).toEqual(fixture.order);
    const next = db.query("SELECT x,y,payload FROM cells WHERE payload IS NOT NULL ORDER BY x,y LIMIT 1");
    const first = next.get();
    expect(first).toEqual({ x: 0, y: 0, payload: "[0]" });
    expect(next.get()).toEqual(first);
    db.run("UPDATE cells SET payload=NULL WHERE x=0 AND y=0");
    expect(next.get()).toEqual({ x: 2, y: 0, payload: "[1]" });
    db.run("UPDATE cells SET payload=NULL WHERE x=2 AND y=0");
    expect(next.get()).toBeNull();
    expect(db.query("SELECT COUNT(*) AS n FROM cells").get()).toEqual({ n: 2 });
  } finally { db.close(); }
});

test("additive candidate is anchored to the exact objects and parses", async () => {
  expect(Bun.SHA256.hash(exact, "hex")).toBe("9739f323fa8c408b12d0875620c9d5abef9458081d2d4ee6e512bef3f1589390");
  const exactRows = JSON.parse(exact.toString()).changes;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const row of rows) {
    expect(exactRows.find((candidate: {path:string}) => candidate.path === row.path)?.after ?? null).toBe(row.before);
    const bytes = readFileSync(join(objects, row.after));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    if (row.path.endsWith(".rs")) expect(parser.parse(bytes.toString()).rootNode.hasError()).toBe(false);
  }
  const source = readFileSync(join(objects, rows[0].after), "utf8");
  expect(source).toContain("if matches!(&outcome.result, Ok(Some(_))) { self.retired_cell = Some(cell); }");
  expect(source).toContain("self.cells.range((Excluded(cell), Unbounded)).next()");
});

test("the original Section close driver quotes and admits one cells frame after numeric cleanup", async () => {
  const followup = readFileSync(join(root, "🗑️generated", "bim-keyboard-and-grid-cell-followup-exact.json"));
  expect(Bun.SHA256.hash(followup, "hex")).toBe("10d2263c5700e2efb1f1418fd7d56e0ae014fb0922b4bd9d3bf65369e9974f31");
  const next = JSON.parse(followup.toString()).changes.find((row: { path: string }) => row.path.includes("🌳️pick-retirement/"));
  expect(next.after).toBe("ed17330c5fcaa9abe3fafff15b94b6824d35eb791bf6cf8875862eb19f4c4305");
  const source = readFileSync(join(objects, next.after), "utf8");
  expect(Bun.SHA256.hash(source, "hex")).toBe(next.after);
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const syntax = parser.parse(source);
  expect(syntax.rootNode.hasError()).toBe(false);
  syntax.delete();
  parser.delete();
  expect(source.indexOf("work.grid_cell_retirement_demand()?")).toBeGreaterThan(source.indexOf("work.grid_numeric_retirement_demand()?"));
  expect(source).toContain("Cell => work.admit_grid_cell_retirement(&mut loan)");
  expect(source).toContain("maximum_copy_bytes: issued.maximum_copy_bytes - handoff");
  expect(source).toContain("progress.copied_bytes += handoff");
});
