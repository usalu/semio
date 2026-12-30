import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { SaxesParser } from "saxes";
import { XMLValidator } from "fast-xml-parser";
import schema from "./svg-root-law.schema.json";
import fixture from "./svg-root-law.json";

test("the SVG document observations have a closed neutral schema", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture)).toBe(true);
  const valid = fixture.cases.find(row => row.name === "minimal svg")!;
  expect(validate({ version: 1, cases: [{ ...valid, expandedRoot: null }] })).toBe(false);
  expect(validate({ version: 1, cases: [{ ...valid, svgRoot: false }] })).toBe(false);
  expect(validate({ version: 1, cases: [{ ...valid, wellFormedXml: false }] })).toBe(false);
  for (const row of fixture.cases) {
    expect(typeof row.namespaceWellFormed).toBe("boolean");
    expect(typeof row.utf8Hex).toBe("string");
  }
});

test("the corpus includes failures after a plausible SVG root", () => {
  for (const name of ["unbound child prefix", "trailing text", "duplicate attribute", "invalid character reference"]) {
    expect(fixture.cases.some(row => row.name === name)).toBe(true);
  }
});

test("XML syntax and expanded root match independent parser observations", () => {
  for (const row of fixture.cases) {
    let syntax = true, namespaced = true, root: { local: string; uri: string } | null = null;
    try { new SaxesParser({ xmlns: false }).write(row.text).close(); } catch { syntax = false; }
    try {
      const parser = new SaxesParser({ xmlns: true });
      parser.on("opentag", tag => { root ??= { local: tag.local, uri: tag.uri }; });
      parser.write(row.text).close();
    } catch { namespaced = false; }
    expect(syntax).toBe(row.wellFormedXml);
    if (!["two roots", "trailing text", "invalid character reference"].includes(row.name)) expect(XMLValidator.validate(row.text) === true).toBe(row.wellFormedXml);
    expect(namespaced).toBe(row.namespaceWellFormed);
    const expanded = namespaced ? root : null;
    expect(expanded).toEqual(row.expandedRoot);
    expect(namespaced && expanded?.local === "svg" && expanded?.uri === "http://www.w3.org/2000/svg").toBe(row.svgRoot);
  }
});

test("fast XML validation alone accepts known invalid documents", () => {
  for (const name of ["two roots", "trailing text", "invalid character reference"]) {
    const row = fixture.cases.find(entry => entry.name === name)!;
    expect(row.wellFormedXml).toBe(false);
    expect(XMLValidator.validate(row.text)).toBe(true);
  }
});

test("stored UTF-8 bytes match TextEncoder and independent SQLite", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const encoded = new TextEncoder().encode(row.text), expected = Buffer.from(row.utf8Hex, "hex");
      expect(Buffer.from(encoded).toString("hex")).toBe(row.utf8Hex);
      expect(db.query("SELECT hex(?1)=hex(?2) AS same").get(encoded, expected)).toEqual({ same: 1 });
    }
  } finally { db.close(); }
});
