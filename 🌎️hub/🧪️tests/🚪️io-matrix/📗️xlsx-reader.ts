import type { Page } from "playwright";

const PACKAGE_NS = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE_NAMESPACES = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships"] as const;
const SHEET_NAMESPACES = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"] as const;

function resolvePart(source: string, target: string | null): string | null {
  if (!target) return null;
  try {
    const url = new URL(target, `https://xlsx.invalid/${source}`);
    return url.origin === "https://xlsx.invalid" && !url.search && !url.hash ? decodeURIComponent(url.pathname.slice(1)) : null;
  } catch { return null; }
}

function relationshipsPath(part: string): string {
  const slash = part.lastIndexOf("/");
  return `${slash < 0 ? "" : part.slice(0, slash + 1)}_rels/${part.slice(slash + 1)}.rels`;
}

/** 📗️ Reads the browser matrix's saved workbook with independent ZIP and XML readers. */
export async function readXlsx(page: Page, bytes: Uint8Array, cellAddress?: string) {
  const { unzipSync } = await import("fflate");
  const entries = unzipSync(bytes);
  const xml = (path: string | null) => path === null || entries[path] === undefined ? "" : new TextDecoder("utf-8", { fatal: true }).decode(entries[path]);
  const invalid = { sheets: 0, sheetNames: [] as (string | null)[], valid: false, text: null };
  if (!entries["[Content_Types].xml"] || !entries["_rels/.rels"]) return invalid;
  const root = await page.evaluate(({ source, packageNs, office }) => {
    const doc = new DOMParser().parseFromString(source, "application/xml");
    if (doc.documentElement.namespaceURI !== packageNs || doc.documentElement.localName !== "Relationships") return null;
    const relation = Array.from(doc.getElementsByTagNameNS(packageNs, "Relationship")).find(node => office.some(ns => node.getAttribute("Type") === `${ns}/officeDocument`) && node.getAttribute("TargetMode") !== "External");
    return relation ? { target: relation.getAttribute("Target"), type: relation.getAttribute("Type") } : null;
  }, { source: xml("_rels/.rels"), packageNs: PACKAGE_NS, office: OFFICE_NAMESPACES });
  const workbookPath = resolvePart("", root?.target ?? null);
  const family = OFFICE_NAMESPACES.findIndex(ns => root?.type === `${ns}/officeDocument`);
  if (workbookPath === null || family < 0) return invalid;
  const workbook = await page.evaluate(({ source, rels, packageNs, officeNs, sheetNs }) => {
    const parser = new DOMParser();
    const doc = parser.parseFromString(source, "application/xml");
    const relations = parser.parseFromString(rels, "application/xml");
    if (doc.documentElement.localName !== "workbook" || doc.documentElement.namespaceURI !== sheetNs || relations.documentElement.localName !== "Relationships" || relations.documentElement.namespaceURI !== packageNs) return null;
    const sheets = Array.from(doc.getElementsByTagNameNS(sheetNs, "sheet"));
    const id = sheets[0]?.getAttributeNS(officeNs, "id");
    const all = Array.from(relations.getElementsByTagNameNS(packageNs, "Relationship"));
    const sheet = all.find(node => node.getAttribute("Id") === id && node.getAttribute("Type") === `${officeNs}/worksheet` && node.getAttribute("TargetMode") !== "External");
    const strings = all.find(node => node.getAttribute("Type") === `${officeNs}/sharedStrings` && node.getAttribute("TargetMode") !== "External");
    return { names: sheets.map(node => node.getAttribute("name")), sheet: sheet?.getAttribute("Target") ?? null, strings: strings?.getAttribute("Target") ?? null };
  }, { source: xml(workbookPath), rels: xml(relationshipsPath(workbookPath)), packageNs: PACKAGE_NS, officeNs: OFFICE_NAMESPACES[family]!, sheetNs: SHEET_NAMESPACES[family]! });
  const sheetPath = resolvePart(workbookPath, workbook?.sheet ?? null);
  if (!workbook || !workbook.names.length || !sheetPath) return invalid;
  const stringsPath = resolvePart(workbookPath, workbook.strings);
  const parsed = await page.evaluate(({ sheet, strings, sheetNs, cellAddress }) => {
    const parser = new DOMParser();
    const worksheet = parser.parseFromString(sheet, "application/xml");
    const shared = parser.parseFromString(strings, "application/xml");
    const cell = Array.from(worksheet.getElementsByTagNameNS(sheetNs, "c")).find(entry => entry.getAttribute("r") === cellAddress);
    const value = cell?.getElementsByTagNameNS(sheetNs, "v")[0]?.textContent;
    const stringText = (entry: Element | undefined) => Array.from(entry?.getElementsByTagNameNS(sheetNs, "t") ?? []).map(part => part.textContent).join("");
    const sharedCell = cell?.getAttribute("t") === "s";
    const sharedEntries = shared.getElementsByTagNameNS(sheetNs, "si");
    const text = cell?.getAttribute("t") === "inlineStr" ? stringText(cell) : sharedCell ? stringText(sharedEntries[Number(value)]) : value ?? null;
    return { valid: worksheet.documentElement.localName === "worksheet" && worksheet.documentElement.namespaceURI === sheetNs && (!sharedCell || (shared.documentElement.localName === "sst" && shared.documentElement.namespaceURI === sheetNs && /^\d+$/u.test(value ?? "") && Number(value) < sharedEntries.length)), text };
  }, { sheet: xml(sheetPath), strings: xml(stringsPath), sheetNs: SHEET_NAMESPACES[family]!, cellAddress });
  return { sheets: workbook.names.length, sheetNames: workbook.names, ...parsed };
}
