/** ♿ Audits the mounted XLSX editor with axe against the exact served release receipt. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import axe from "axe-core";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { inBrowser, target } from "./xlsx-user-grid.ts";
import { rowCells, workbook } from "./xlsx-user-workbook.ts";

const [url, out, receipt, locale] = process.argv.slice(2);
assert(url && out && receipt && (locale === "en" || locale === "de"),
  "provide the site URL, generated output directory, receipt SHA-256 and locale");
target.url = url;
await verifyServedReceipt(url, receipt);
mkdirSync(out, { recursive: true });

await inBrowser(async j => {
  const sheet = locale === "en" ? "Orders" : "Bestellungen";
  const label = locale === "en" ? "Item" : "Artikel";
  await j.open(workbook([{ name: sheet, cells: rowCells([[label, "Qty"], ["A", 2], ["B", 3]]) }]), "Accessibility.xlsx", sheet, { A1: label, B2: "2" });
  await j.page.addScriptTag({ content: axe.source });
  const result = await j.page.evaluate(async () => {
    const report = await window.axe.run({
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
      resultTypes: ["violations", "incomplete", "passes"],
      elementRef: true,
    });
    const describe = ({ id, impact, description, nodes }: import("axe-core").Result) => ({
      id, impact, description, nodes: nodes.map(({ target, failureSummary, html, element }) => ({
        target, failureSummary, html,
        text: element instanceof HTMLElement ? element.innerText.trim().slice(0, 240) : undefined,
      })),
    });
    return { passes: report.passes.map(({ id }) => id), violations: report.violations.map(describe), incomplete: report.incomplete.map(describe) };
  });
  const grid = await j.grid(sheet).ariaSnapshot();
  assert(grid.includes(sheet), "the workbook grid has a localized accessible name");
  await verifyServedReceipt(url, receipt);
  writeFileSync(join(out, "axe.json"), JSON.stringify({ receiptSha256: receipt, locale, touch: Boolean(process.env.XLSX_TOUCH), grid, ...result }, null, 2) + "\n");
  console.log(`[${locale}] ${result.passes.length} axe rules passed, ${result.violations.map(rule => rule.id + ":" + rule.nodes.length).join(", ") || "no violations"}`);
}, { clipboard: false })(locale, "release-accessibility", out);
