import { expect, test } from "bun:test";
import { strToU8, strFromU8, zipSync, unzipSync } from "fflate";
import { XMLBuilder } from "fast-xml-parser";
import { JSDOM } from "jsdom";
import fixture from "./workbook-identity.json" with { type: "json" };
import { requireWorkbookSpaceName } from "./verify-workbook.ts";

function workbook(rows: string[][]): Uint8Array {
  const xml = new XMLBuilder({ ignoreAttributes: false });
  const worksheet = xml.build({ worksheet: { "@_xmlns": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", sheetData: { row: rows.map((row, i) => ({ "@_r": i + 1, c: row.map((text, j) => ({ "@_r": String.fromCharCode(65 + j) + (i + 1), "@_t": "inlineStr", is: { t: { "@_xml:space": "preserve", "#text": text } } })) })) } } });
  const files = {
    "xl/workbook.xml": '<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="elements" r:id="rId1"/></sheets></workbook>',
    "xl/_rels/workbook.xml.rels": '<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>',
    "xl/worksheets/sheet1.xml": worksheet,
  };
  return zipSync(Object.fromEntries(Object.entries(files).map(([name, text]) => [name, strToU8(text)])));
}
for (const row of fixture.cases) test(row.name, () => {
  const bytes = workbook([row.headers, ...row.rows]);
  const data = unzipSync(bytes);
  const dom = new JSDOM(strFromU8(data["xl/worksheets/sheet1.xml"]), { contentType: "application/xml" });
  try {
    const actual = [...dom.window.document.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "row")].map(node => [...node.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "t")].map(cell => cell.textContent));
    expect(actual).toEqual([row.headers, ...row.rows]);
    if (row.allowed) expect(() => requireWorkbookSpaceName(bytes, fixture.expected.id, fixture.expected.name)).not.toThrow();
    else expect(() => requireWorkbookSpaceName(bytes, fixture.expected.id, fixture.expected.name)).toThrow();
  } finally { dom.window.close(); }
});
