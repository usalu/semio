import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

type Opening = { id: string; host: string };
type Fixture = { regions: string[]; openings: Opening[]; hidden: string[]; expected: string[] };
const root = import.meta.dirname;
const objects = join(root, "🗑️generated", "sheet-objects");
const review = readFileSync(join(root, "bim-section-opening-order-review.json"));
const changes = JSON.parse(review.toString()).changes as { path: string; after: string }[];
const fixtureRow = changes.find(row => row.path.endsWith("opening-order.json"))!;

function ordered(fixture: Fixture) {
  const hidden = new Set(fixture.hidden);
  const shapes = fixture.regions.filter(id => !hidden.has(id)).toReversed();
  const byHost = new Map<string, string[]>();
  for (const { id, host } of fixture.openings) {
    if (hidden.has(id)) continue;
    const entries = byHost.get(host) ?? [];
    entries.push(id);
    byHost.set(host, entries);
  }
  const output: string[] = [];
  for (const shape of shapes.toReversed()) {
    output.push(...(byHost.get(shape) ?? []), shape);
    byHost.delete(shape);
  }
  return output.reverse();
}

function legacy(fixture: Fixture) {
  const hidden = new Set(fixture.hidden);
  const shapes = fixture.regions.filter(id => !hidden.has(id)).toReversed();
  for (const { id, host } of fixture.openings) {
    if (hidden.has(id)) continue;
    const position = shapes.lastIndexOf(host);
    if (position >= 0) shapes.splice(position + 1, 0, id);
  }
  return shapes;
}

test("unfilled Section opening order agrees with SQLite and the former insertion algorithm", () => {
  const fixture = JSON.parse(readFileSync(join(objects, fixtureRow.after), "utf8")) as Fixture;
  const db = new Database(":memory:");
  try {
    const rows = db.query<{ id: string }, [string]>(`
      WITH
        f(document) AS (VALUES (json(?))),
        hidden AS (SELECT value AS id FROM f, json_each(document, '$.hidden')),
        visible AS (
          SELECT CAST(key AS INTEGER) AS position, value AS id
          FROM f, json_each(document, '$.regions')
          WHERE value NOT IN (SELECT id FROM hidden)
        ),
        openings AS (
          SELECT CAST(key AS INTEGER) AS ordinal, json_extract(value, '$.id') AS id, json_extract(value, '$.host') AS host
          FROM f, json_each(document, '$.openings')
          WHERE json_extract(value, '$.id') NOT IN (SELECT id FROM hidden)
        ),
        hosts AS (SELECT id, MIN(position) AS position FROM visible GROUP BY id),
        output AS (
          SELECT id, position, 0 AS kind, 0 AS ordinal FROM visible
          UNION ALL
          SELECT openings.id, hosts.position, 1, openings.ordinal FROM openings JOIN hosts ON hosts.id = openings.host
        )
      SELECT id FROM output ORDER BY position DESC, kind, ordinal DESC
    `).all(JSON.stringify(fixture)).map(row => row.id);
    expect(rows).toEqual(fixture.expected);
    expect(legacy(fixture)).toEqual(rows);
    expect(ordered(fixture)).toEqual(rows);
    for (let count = 1; count <= 96; count++) {
      const regions = Array.from({ length: count }, (_, i) => `host-${i % 7}`);
      const openings = Array.from({ length: count }, (_, i) => ({ id: `opening-${i}`, host: `host-${(i * 3 + count) % 9}` }));
      const hidden = ["host-2", "opening-5", "opening-18"];
      const source = { regions, openings, hidden, expected: [] };
      expect(ordered(source)).toEqual(legacy(source));
    }
  } finally { db.close(); }
});

test("exact Section pick uses an ordered host index and parses", async () => {
  expect(Bun.SHA256.hash(review, "hex")).toBe("9f0df8d9ae632d0c6269d31f65040bec9b9f380d3d834e40dca3c31ad04eef63");
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const row of changes) {
    const bytes = readFileSync(join(objects, row.after));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    if (row.path.endsWith(".rs")) expect(parser.parse(bytes.toString()).rootNode.hasError()).toBe(false);
  }
  const source = readFileSync(join(objects, changes[0]!.after), "utf8");
  expect(source).toContain("holes_by_host.remove(shape.element.as_str())");
  expect(source).not.toContain("shapes.iter().rposition");
});
