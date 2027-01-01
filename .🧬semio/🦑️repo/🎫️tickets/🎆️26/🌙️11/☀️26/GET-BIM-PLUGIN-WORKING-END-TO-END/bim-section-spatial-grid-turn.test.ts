import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const root = import.meta.dirname, objects = join(root, "🗑️generated", "sheet-objects");
const review = readFileSync(join(root, "bim-section-spatial-grid-turn-review.json"));
expect(Bun.SHA256.hash(review, "hex")).toBe("459d5d71fdfe1951e2aaad7364c177d3e9e6e2cfb6e8edae5187a168ca68b2f1");
const changes = JSON.parse(review.toString()).changes as { path: string; before: string | null; after: string }[];
const fixture = JSON.parse(readFileSync(join(objects, changes[2]!.after), "utf8"));

test("spatial grid turn fixture agrees with a separate rectangle oracle", () => {
  const db = new Database(":memory:");
  try {
    const query = db.query<{ id: number }, [string, number, number, number, number]>(`
      SELECT CAST(key AS INTEGER) AS id FROM json_each(?)
      WHERE json_extract(value, '$[0]') <= ?4 AND json_extract(value, '$[2]') >= ?2
        AND json_extract(value, '$[1]') <= ?5 AND json_extract(value, '$[3]') >= ?3
      ORDER BY id
    `);
    for (const window of fixture.windows) {
      expect(query.all(JSON.stringify(fixture.bounds), ...window.box as [number, number, number, number]).map(row => row.id)).toEqual(window.hits);
    }
    const turns = db.query<{ last: number }, [number, string]>(`
      WITH RECURSIVE tick(i, remaining) AS (
        SELECT 0, ?1 UNION ALL SELECT i+1, MAX(0, remaining - json_extract(?2, '$[' || (i % 3) || ']')) FROM tick WHERE remaining > 0
      )
      SELECT MAX(i) AS last FROM tick
    `);
    expect(turns.get(4, JSON.stringify(fixture.budgets))?.last).toBe(5);
    expect(turns.get(8, JSON.stringify(fixture.budgets))?.last).toBe(9);
  } finally { db.close(); }
});

test("exact spatial grid work and production regression are pinned and parse", async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const row of changes) {
    const bytes = readFileSync(join(objects, row.after));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    if (row.path.endsWith(".rs")) expect(parser.parse(bytes.toString()).rootNode.hasError()).toBe(false);
  }
  const staged = readFileSync(join(objects, changes[0]!.after), "utf8");
  expect(staged).toContain("pub fn advance(&mut self, budget: usize)");
  expect(staged).toContain("budget - measured");
  expect(staged).toContain("(self.remaining() == 0).then(|| self.grid.take())");
});
