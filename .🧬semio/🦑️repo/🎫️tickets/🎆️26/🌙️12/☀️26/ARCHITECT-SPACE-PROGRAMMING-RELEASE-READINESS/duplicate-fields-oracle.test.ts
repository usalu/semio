import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { csvFormatRows, csvParseRows } from "d3-dsv";
import { unzipSync, strFromU8 } from "fflate";
import { JSDOM } from "jsdom";
import { createDuplicateFieldWorkbook } from "./workbook-import.ts";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/";
const fixture = JSON.parse(readFileSync(root + "🧪️tests/🧫️fixtures/🔣️duplicate-fields.json", "utf8"));
test("neutral duplicate-column cases preserve the first named field", () => {
  for (const row of fixture.cases) {
    const [headers, values] = csvParseRows(csvFormatRows([row.headers, row.values]));
    const names = headers.map((name: string) => row.route === "register" ? name.toLowerCase() : name);
    expect(values[names.indexOf("name")]).toBe(row.expected);
    expect(headers.filter((name: string, index: number) => names.indexOf(names[index]) !== index)).toEqual(row.duplicates);
  }
  const bytes = createDuplicateFieldWorkbook("id-1", "First duplicate", "Second duplicate");
  const files = unzipSync(bytes);
  const dom = new JSDOM(strFromU8(files["xl/worksheets/sheet1.xml"]), { contentType: "application/xml" });
  try {
    const rows = [...dom.window.document.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "row")].map(node => [...node.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "t")].map(cell => cell.textContent));
    expect(rows).toEqual([["id", "name", "name"], ["id-1", "First duplicate", "Second duplicate"]]);
  } finally { dom.window.close(); }
});
test("Rust typed-table owner selects one occurrence and reports duplicates", () => {
  const source = readFileSync(root + "📊️tables/🦀️.rs", "utf8");
  expect(source).toContain("else if !seen_columns.insert(name.as_str()) { self.report(TableProblem::DuplicateColumn");
  expect(source).toContain("if !columns[column] { continue; }");
  expect(source).toContain('TableProblem::DuplicateColumn => ("duplicate column was not imported", "doppelte Spalte wurde nicht importiert")');
});
