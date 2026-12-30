import { expect, test } from "bun:test";
import { strToU8, strFromU8, zipSync, unzipSync } from "fflate";
import { XMLBuilder } from "fast-xml-parser";
import { JSDOM } from "jsdom";
import fixture from "./report-workbook.json" with { type: "json" };
import { requireWorkbookReport } from "./verify-workbook.ts";
function workbook(rows: string[][]): Uint8Array {
  const xml = new XMLBuilder({ ignoreAttributes: false });
  const sheet = xml.build({ worksheet: { "@_xmlns": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", sheetData: { row: rows.map((row, i) => ({ "@_r": i + 1, c: row.map((text, j) => ({ "@_r": String.fromCharCode(65 + j) + (i + 1), "@_t": "inlineStr", is: { t: { "@_xml:space": "preserve", "#text": text } } })) })) } } });
  return zipSync(Object.fromEntries(Object.entries({
    "xl/workbook.xml": '<workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="reports" r:id="rId1"/></sheets></workbook>',
    "xl/_rels/workbook.xml.rels": '<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>',
    "xl/worksheets/sheet1.xml": sheet,
  }).map(([name, text]) => [name, strToU8(text)])));
}
for (const row of fixture.cases) test(row.name, () => {
  const bytes = workbook([row.headers, ...row.rows]);
  const sheet = new JSDOM(strFromU8(unzipSync(bytes)["xl/worksheets/sheet1.xml"]!), { contentType: "application/xml" });
  try {
    const parsed = [...sheet.window.document.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "row")].map(node => [...node.getElementsByTagNameNS("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "t")].map(cell => cell.textContent));
    expect(parsed).toEqual([row.headers, ...row.rows]);
    const verify = () => requireWorkbookReport(bytes, fixture.expected.id, fixture.expected.heading, fixture.expected.bullet);
    if (row.allowed) expect(verify).not.toThrow(); else expect(verify).toThrow();
  } finally { sheet.window.close(); }
});

test("English selected report and visible count", () => {
  const sections = JSON.stringify([{ heading: "Overview", body: "Purpose", bullets: ["2 elements"] }]);
  expect(() => requireWorkbookReport(workbook([["id", "kind", "sections"], ["report-42", "executiveSummary", sections]]), "report-42", "Overview", "2 elements")).not.toThrow();
});
