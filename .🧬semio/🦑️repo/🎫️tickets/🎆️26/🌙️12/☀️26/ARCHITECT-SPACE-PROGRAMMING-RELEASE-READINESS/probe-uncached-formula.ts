import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { csvParseRows } from "d3-dsv";
import { chromium } from "playwright";
import { createUncachedFormulaWorkbook } from "./formula-workbook.ts";
import { requireWorkbookSpaceName } from "./verify-workbook.ts";
import cases from "./pages-smoke.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const row = cases[0]!;
  const page = await browser.newPage({ locale: row.locale, viewport: { width: 1440, height: 900 } });
  page.setDefaultTimeout(25_000);
  const fatal = Promise.withResolvers<never>();
  page.on("pageerror", error => fatal.reject(error));
  page.on("console", event => {
    const message = event.text();
    if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(message))
      fatal.reject(new Error(message.slice(0, 1000)));
  });
  const test = async () => {
    await page.goto(new URL("/?example=demo", origin).href);
    const register = page.locator('[data-surface-window-kind-id="architect-register"]');
    await register.getByRole("button", { name: row.spaces[0], exact: true }).click();
    await page.getByText("Catalogue", { exact: true }).click();
    console.log("Exchange entries:", (await page.getByText(/export|import/i).allTextContents()).map(text => text.trim()).filter(text => text.length < 110));
    const download = async (label: string) => {
      const [file] = await Promise.all([
        page.waitForEvent("download"),
        page.getByText(label, { exact: true }).click(),
      ]);
      const path = await file.path();
      assert.ok(path);
      return readFile(path);
    };
    const [header, ...records] = csvParseRows((await download(row.workbench.exportCsv)).toString("utf8"));
    assert.ok(header);
    const record = records.find(c => c[header.indexOf("register")] === "elements" && c[header.indexOf("name")] === row.spaces[0]);
    const id = record?.[header.indexOf("id")];
    assert.ok(id);
    console.log("Historical proof exported the selected Space as CSV.");
    requireWorkbookSpaceName(await download("Export program"), id, row.spaces[0]!);
    console.log("Historical proof exported a workbook with the selected Space.");
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser"),
      page.getByText(row.workbench.importFile, { exact: true }).click(),
    ]);
    console.log("Historical proof offered an XLSX file chooser.");
    const name = row.workbench.workbookImportedName;
    await chooser.setFiles({
      name: "space-update.xlsx",
      mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
      buffer: Buffer.from(createUncachedFormulaWorkbook(id)),
    });
    const previous = register.getByRole("button", { name: row.spaces[0], exact: true });
    try { await previous.waitFor({ state: "hidden", timeout: 12_000 }); console.log("old room label retired"); } catch { console.log("old room label remained for 12 seconds"); }
    const [afterHeader, ...afterRows] = csvParseRows((await download(row.workbench.exportCsv)).toString("utf8"));
    const after = afterRows.find(c => c[afterHeader.indexOf("register")] === "elements" && c[afterHeader.indexOf("id")] === id);
    console.log("uncached formula import observed", JSON.stringify({ identity: id, before: row.spaces[0], after: after?.[afterHeader.indexOf("name")] ?? null }));

  };
  await Promise.race([test(), fatal.promise]);
} finally { await browser.close(); }
