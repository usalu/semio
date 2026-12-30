import { expect, test } from "bun:test";
import { strFromU8, unzipSync } from "fflate";
import { JSDOM } from "jsdom";
import cases from "./pages-smoke.json" with { type: "json" };
import { createAmbiguousIdentityWorkbook, createRegisterWorkbook } from "./workbook-import.ts";
import { createUncachedFormulaWorkbook } from "./formula-workbook.ts";

const domain = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

for (const row of cases) {
  test(`${row.locale} XLSX updates a register record by ID`, () => {
    const id = "admitted-id";
    const source = createRegisterWorkbook(id, row.workbench.workbookImportedName);
    const files = unzipSync(source);
    expect(Object.keys(files).sort()).toEqual([
      "[Content_Types].xml",
      "_rels/.rels",
      "xl/_rels/workbook.xml.rels",
      "xl/workbook.xml",
      "xl/worksheets/sheet1.xml",
    ]);
    const doc = (path: string) => new JSDOM(strFromU8(files[path]!), { contentType: "application/xml" }).window.document;
    const book = doc("xl/workbook.xml");
    expect(book.getElementsByTagNameNS(domain, "sheet")[0]?.getAttribute("name")).toBe("registers");
    const sheet = doc("xl/worksheets/sheet1.xml");
    const rows = [...sheet.getElementsByTagNameNS(domain, "row")].map(node =>
      [...node.getElementsByTagNameNS(domain, "t")].map(cell => cell.textContent),
    );
    expect(rows).toEqual([
      ["register", "id", "name"],
      ["elements", id, row.workbench.workbookImportedName],
    ]);
  });
}

test("the refusal workbook supplies two identities for each typed element row", () => {
  const files = unzipSync(createAmbiguousIdentityWorkbook("existing-space", "Rejected space name"));
  const doc = (path: string) => new JSDOM(strFromU8(files[path]!), { contentType: "application/xml" });
  const book = doc("xl/workbook.xml");
  const sheet = doc("xl/worksheets/sheet1.xml");
  try {
    expect(book.window.document.getElementsByTagNameNS(domain, "sheet")[0]?.getAttribute("name")).toBe("elements");
    const rows = [...sheet.window.document.getElementsByTagNameNS(domain, "row")].map(node =>
      [...node.getElementsByTagNameNS(domain, "t")].map(cell => cell.textContent),
    );
    expect(rows).toEqual([
      ["id", "name", "id"],
      ["ambiguous-first-id", "Rejected space name", "existing-space"],
      ["ambiguous-second-id", "Rejected space name (second row)", "existing-space"],
    ]);
  } finally {
    book.window.close();
    sheet.window.close();
  }
});


test("the formula refusal workbook addresses the existing register without a cache", () => {
  const files = unzipSync(createUncachedFormulaWorkbook("existing-space"));
  const sheet = new JSDOM(strFromU8(files["xl/worksheets/sheet1.xml"]!), { contentType: "application/xml" });
  try {
    const cells = [...sheet.window.document.getElementsByTagNameNS(domain, "c")];
    const formula = cells.find(cell => cell.getAttribute("r") === "C2")!;
    expect(formula.getElementsByTagNameNS(domain, "f")[0]?.textContent).toBe('CONCAT("Formula"," room")');
    expect(formula.getElementsByTagNameNS(domain, "v")).toHaveLength(0);
    expect(cells.find(cell => cell.getAttribute("r") === "B2")?.textContent).toBe("existing-space");
  } finally { sheet.window.close(); }
});
