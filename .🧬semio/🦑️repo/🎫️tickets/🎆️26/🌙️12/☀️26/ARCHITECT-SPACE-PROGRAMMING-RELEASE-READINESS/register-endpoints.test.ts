import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { csvFormat, csvParse, csvParseRows, tsvFormat, tsvParse } from "d3-dsv";
const base = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = JSON.parse(readFileSync(base + "/🚪️io/📊️tables/🔣️.json", "utf8"));
const fixture = JSON.parse(readFileSync(base + "/🚪️io/🧪️tests/🧫️fixtures/🔣️register-endpoints.json", "utf8"));
test("explicit endpoints round-trip in CSV and TSV", () => {
  const valid = new Ajv({strict:false}).compile(schema);
  expect(fixture.columns).toEqual(schema["x-semio-columns"]);
  const existing = csvParseRows(readFileSync(base + "/🚪️io/🧪️tests/🧫️fixtures/📊️registers/📊️.csv", "utf8"));
  const expected = JSON.parse(readFileSync(base + "/🚪️io/🧪️tests/🧫️fixtures/📊️registers/🔣️.json", "utf8"));
  expect(existing[0]).toEqual(fixture.columns);
  expect(existing).toEqual([expected.header, ...expected.rows]);
  for(const row of fixture.cases) expect(valid(row)).toBe(true);
  for(const [format,parse] of [[csvFormat,csvParse],[tsvFormat,tsvParse]] as const) {
    const rows = parse(format(fixture.cases,fixture.columns));
    for(let i=0;i<rows.length;i++) for(const key of ["id","fromId","toId","source"]) expect(rows[i][key]).toBe(fixture.cases[i][key] ?? "");
  }
});
test("register owner consumes explicit endpoint columns", () => {
  const source=readFileSync(base + "/🚪️io/📊️tables/🦀️.rs", "utf8");
  expect(source.includes('"fromId", "toId"')).toBe(true);
  expect(source.includes("source.split_once('>')")).toBe(false);
});
