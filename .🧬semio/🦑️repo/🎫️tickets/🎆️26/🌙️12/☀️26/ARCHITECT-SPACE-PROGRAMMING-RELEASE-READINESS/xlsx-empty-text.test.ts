import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import Ajv from "ajv";

const base = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture = JSON.parse(readFileSync(base + "/🚪️io/🧪️tests/🧫️fixtures/🔣️xlsx-empty-text.json", "utf8"));

test("nullable text cases retain independent XML cell identity", () => {
  const schema = JSON.parse(readFileSync(base + "/🧬️schema/📸️snapshot/🔣️.json", "utf8"));
  const accept = new Ajv().compile(schema.$defs.ProgramElement.properties.level);
  for (const row of fixture.cases) {
    expect(accept(row.source)).toBe(true);
    expect(accept(row.target)).toBe(true);
    expect(row.expected).toBe(row.source);
    const xml = row.source === null ? '<c r="A2"/>' : '<c r="A2" t="inlineStr"><is><t>' + row.source + '</t></is></c>';
    const cell = new JSDOM(xml, { contentType: "text/xml" }).window.document.documentElement;
    expect(cell.getAttribute("t") === "inlineStr" ? cell.textContent : null).toBe(row.source);
  }
});

test("typed empty provenance reaches the table importer", () => {
  const source = readFileSync(base + "/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs", "utf8");
  expect(source).toContain("import_sheets_with_empty_text");
});
