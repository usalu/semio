import { strToU8, zipSync } from "fflate";
import { describe, expect, it } from "vitest";
import fixture from "./🧫️xlsx-sheet.json";
import { readXlsx } from "./📗️xlsx-reader.ts";
import { ensureRepositoryBrowserPathV1 } from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";

describe("XLSX workbook sheet order", () => {
  it("reads the first workbook sheet independently of ZIP entry order", async () => {
    ensureRepositoryBrowserPathV1(process.cwd(), process.env);
    const { chromium } = await import("playwright");
    const browser = await chromium.launch({ headless: true });
    try {
      const page = await browser.newPage();
      const bytes = zipSync(Object.fromEntries(Object.entries(fixture.parts).map(([name, value]) => [name, strToU8(value)])));
      const result = await readXlsx(page, bytes, "A1");
      expect(result.valid).toBe(true);
      expect(result.text).toBe(fixture.firstCell);
      const missing = { ...fixture.parts, "books/_rels/main.xml.rels": fixture.parts["books/_rels/main.xml.rels"].replace('Id="rId1"', 'Id="missing"') };
      const missingBytes = zipSync(Object.fromEntries(Object.entries(missing).map(([name, value]) => [name, strToU8(value)])));
      expect((await readXlsx(page, missingBytes, "A1")).valid).toBe(false);
      const strict = Object.fromEntries(Object.entries(fixture.parts).map(([name, value]) => [name, value.replaceAll("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main").replaceAll("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships")]));
      const strictBytes = zipSync(Object.fromEntries(Object.entries(strict).map(([name, value]) => [name, strToU8(value)])));
      const strictResult = await readXlsx(page, strictBytes, "A1");
      expect(strictResult.valid).toBe(true);
      expect(strictResult.text).toBe(fixture.firstCell);
      const unrelated = zipSync({ ...Object.fromEntries(Object.entries(fixture.parts).map(([name, value]) => [name, strToU8(value)])), "other.xml": new Uint8Array([0xff]) });
      expect((await readXlsx(page, unrelated, "A1")).text).toBe(fixture.firstCell);
      const wrongNamespace = { ...fixture.parts, "books/main.xml": fixture.parts["books/main.xml"].replace("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "urn:wrong") };
      expect((await readXlsx(page, zipSync(Object.fromEntries(Object.entries(wrongNamespace).map(([name, value]) => [name, strToU8(value)]))), "A1")).valid).toBe(false);
      const wrongType = { ...fixture.parts, "_rels/.rels": fixture.parts["_rels/.rels"].replace('/officeDocument"', '/worksheet"') };
      expect((await readXlsx(page, zipSync(Object.fromEntries(Object.entries(wrongType).map(([name, value]) => [name, strToU8(value)]))), "A1")).valid).toBe(false);
      const wrongSheetType = { ...fixture.parts, "books/_rels/main.xml.rels": fixture.parts["books/_rels/main.xml.rels"].replace('/worksheet"', '/chartsheet"') };
      expect((await readXlsx(page, zipSync(Object.fromEntries(Object.entries(wrongSheetType).map(([name, value]) => [name, strToU8(value)]))), "A1")).valid).toBe(false);
      const wrongOfficeNamespace = { ...fixture.parts, "books/main.xml": fixture.parts["books/main.xml"].replace("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "urn:bad/relationships") };
      expect((await readXlsx(page, zipSync(Object.fromEntries(Object.entries(wrongOfficeNamespace).map(([name, value]) => [name, strToU8(value)]))), "A1")).valid).toBe(false);
    } finally {
      await browser.close();
    }
  });
});
