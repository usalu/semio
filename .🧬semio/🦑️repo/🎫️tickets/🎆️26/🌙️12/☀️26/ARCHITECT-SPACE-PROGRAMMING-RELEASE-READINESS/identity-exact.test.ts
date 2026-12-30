import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { csvFormat, csvParse, tsvFormat, tsvParse } from "d3-dsv";
import Ajv from "ajv";
const base = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture = JSON.parse(readFileSync(base + "/🚪️io/🧪️tests/🧫️fixtures/🔣️identity-exact.json", "utf8"));

test("CSV and TSV preserve distinct valid IDs", () => {
  const schema = JSON.parse(readFileSync(base + "/🧬️schema/📸️snapshot/🔣️.json", "utf8"));
  const accept = new Ajv().compile(schema.$defs.ProgramElement.properties.id);
  for (const row of fixture.cases) expect(accept(row.id)).toBe(true);
  for (const [format, parse] of [[csvFormat, csvParse], [tsvFormat, tsvParse]] as const) {
    const rows = parse(format(fixture.cases));
    expect(rows.map(row => row.id)).toEqual(fixture.cases.map((row: {id:string}) => row.id));
    expect(new Set(rows.map(row => row.id)).size).toBe(fixture.cases.length);
  }
  const edge = fixture.edge;
  const [row] = csvParse(csvFormat([{fromId: edge.from, toId: edge.to}]));
  expect([row.fromId, row.toId]).toEqual([edge.from, edge.to]);
});

test("register import retains authored ID and endpoint text", () => {
  const source = readFileSync(base + "/🚪️io/📊️tables/🦀️.rs", "utf8");
  expect(source).toContain("let id = cell(1).unwrap_or_default();");
  expect(source).not.toContain(".map(|(a, b)| (a.trim(), b.trim()))");
});
