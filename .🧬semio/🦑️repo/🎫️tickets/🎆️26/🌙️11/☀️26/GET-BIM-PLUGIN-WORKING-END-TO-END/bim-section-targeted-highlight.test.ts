import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import fixture from "./bim-section-targeted-highlight.vectors.json";

test("targeted highlights look up unique requested geometry in stable order", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query<{ id: string; geometry: number }, [string]>(`
      WITH f(document) AS (VALUES (json(?))),
      requested AS (SELECT DISTINCT value AS id FROM f, json_each(document, '$.requested')),
      geometry AS (
        SELECT json_extract(value, '$.id') AS id, json_extract(value, '$.geometry') AS geometry
        FROM f, json_each(document, '$.rows')
      )
      SELECT geometry.* FROM geometry JOIN requested USING (id) ORDER BY id
    `).all(JSON.stringify(fixture)).map(row => [row.id, row.geometry]);
    const index = new Map(fixture.rows.map(row => [row.id, row.geometry]));
    const targets = [...new Set(fixture.requested)].sort().flatMap(id => index.has(id) ? [[id, index.get(id)]] : []);
    expect(oracle).toEqual(fixture.expected);
    expect(targets).toEqual(oracle);
  } finally { db.close(); }
});

test("exact Section highlight postimages use point lookups and parse as Rust", async () => {
  const root = import.meta.dirname;
  const bytes = readFileSync(join(root, "bim-section-targeted-highlight-review.json"));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe("660ddbb7d738941697801014fd2bc6b2b06bdc5a8145ab68f0ca43c29bbd2f80");
  const oracle = JSON.parse(bytes.toString()).changes as { path: string; after: string }[];
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const text = oracle.map(row => {
    const bytes = readFileSync(join(root, "🗑️generated", "sheet-objects", row.after));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe(row.after);
    const source = bytes.toString();
    expect(parser.parse(source).rootNode.hasError()).toBe(false);
    return source;
  });
  expect(text[0]).toContain("only.is_none().then_some(all)");
  expect(text[0]).toContain("inference.opening_frames.get(key)");
  expect(text[0]).toContain("inference.spaces.get(key)");
  expect(text[1]).toContain("unlined_lines(snapshot, inference, config, selection)");
  expect(text[1]).toContain("unlined_lines(snapshot, inference, config, &hover)");
});
