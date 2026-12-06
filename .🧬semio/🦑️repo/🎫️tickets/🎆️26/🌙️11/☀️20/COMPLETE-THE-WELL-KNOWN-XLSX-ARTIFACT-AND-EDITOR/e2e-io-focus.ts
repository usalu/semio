/** 🪟 Verifies inline formatting, natural XLSX round trips, and document export after closing an imported copy. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {budgetWorkbook} from "./e2e-fixture.ts";
import {session} from "./e2e-harness.ts";
import {oracle, workbook} from "./e2e-workbook.ts";

const [locale, serve] = process.argv.slice(2);
assert((locale === "en" || locale === "de") && serve, "Provide a locale and the S dev server URL.");
const out = join(import.meta.dir, "🗑️generated", `io-focus-${locale}`);
const s = await session(locale, serve, out);
const {page, waitFor} = s;
const {editDetails, partIndex, setCell} = workbook(s);
const initialValue = locale === "de" ? "350,25" : "350.25";
const activeCell = page.locator('[role="grid"][aria-label="Data"] input[aria-label="B3"]:visible').first();
const cellIs = (expected: string, timeout = 60_000) => waitFor(timeout, async () => await activeCell.inputValue({timeout: 1_000}).catch(() => null) === expected);
try {
  await s.boot();
  const original = await s.openViaPicker(budgetWorkbook(true), "Original.xlsx");
  assert(original.opened.length > 0 && await cellIs(initialValue), "The original workbook must show its initial value.");
  const sheetPart = await partIndex("xl/worksheets/sheet1.xml");
  assert(sheetPart >= 0, "The worksheet must be available in Details.");
  const rows = `/xmlParts/${sheetPart}/document/root/children/2/children`;
  assert.equal(await editDetails(`${rows}/2/children/1/attrs/1/value`, "5"), "details-field");
  assert.equal(await editDetails(`${rows}/3/children/0/attrs/1/value`, "4"), "details-field");
  const initial = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "initial.xlsx"));
  assert(initial.ok, JSON.stringify(initial.notes));
  const originalFormat = oracle(initial.path);
  assert.equal(originalFormat.sheets.Data?.cells.B3?.numberFormat, "0.00");
  assert.equal(originalFormat.sheets.Data?.cells.A4?.numberFormat, "0%");
  const kept = await page.locator('[data-semio-local-document-id][aria-current="true"]').first().getAttribute("data-semio-local-document-id", {timeout: 10_000});
  assert(kept, "Saving the original must create a local catalog entry.");
  await setCell("Data", "B3", "888");
  assert(await cellIs("888"), "The original workbook must diverge from the saved copy.");

  const copy = await s.openViaPicker(new Uint8Array(readFileSync(initial.path)), "Copy.xlsx");
  assert(copy.opened.length > 0 && await cellIs(initialValue), "The copy must retain the saved value.");
  const restored = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "copy.xlsx"));
  assert(restored.ok, JSON.stringify(restored.notes));
  assert.deepEqual(oracle(restored.path).sheets, originalFormat.sheets);
  await s.closeWindows(copy.opened);
  const copyClosed = await waitFor(90_000, async () => (await s.windowIds()).every(id => !copy.opened.includes(id)));
  if (!copyClosed) {
    const tabs = await page.locator('[data-slot="mode-dock-tab"]').evaluateAll(elements => elements.map(tab => ({id: tab.getAttribute("data-window-id"), name: tab.textContent?.trim(), close: !!tab.querySelector('[data-slot="mode-dock-tab-close"]')})));
    throw new Error(`The copied workbook did not close. ${JSON.stringify({copy: copy.opened, active: await s.windowIds(), tabs, notices: (await s.notices()).slice(-6), faults: s.faults})}`);
  }
  const fallback = await s.download(() => s.clickAction("exportArtifactDocument"), join(out, "after-close.semio-archive"));
  assert(fallback.ok && fallback.name.endsWith(".semio-archive"), JSON.stringify(fallback.notes));

  await page.locator(`[data-semio-local-document-id=${JSON.stringify(kept)}]`).click({timeout: 15_000});
  assert(await cellIs("888", 120_000), "Reopening the original must restore its later edit.");

  const archive = await s.download(() => s.clickAction("exportArtifactDocument"), join(out, "original.semio-archive"));
  assert(archive.ok && archive.name.endsWith(".semio-archive"), JSON.stringify(archive.notes));
  const beforeImport = await s.windowIds();
  const noticeCursor = (await s.notices()).length;
  page.removeAllListeners("filechooser");
  page.once("filechooser", chooser => { void chooser.setFiles([{name: archive.name, mimeType: "application/octet-stream", buffer: readFileSync(archive.path)}]); });
  await s.clickAction("importArtifactDocument");
  const imported = await waitFor(90_000, async () => {
    const notices = (await s.notices()).slice(noticeCursor);
    return notices.some(notice => notice.startsWith("shell.documentTransfer.imported|")) && (await s.windowIds()).some(id => !beforeImport.includes(id));
  });
  assert(imported && await cellIs("888"), "The archive must reopen the original edited workbook in a fresh window.");
  const importedFile = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "imported.xlsx"));
  assert(importedFile.ok, JSON.stringify(importedFile.notes));
  const recalculated = oracle(importedFile.path);
  assert.equal(recalculated.sheets.Data?.cells.B3?.value, 888);
  assert.equal(recalculated.sheets.Data?.cells.B4?.cached, 2088.5);
  assert.equal(Number(recalculated.recalculated["DATA!B4"]), 2088.5);
  assert(s.verdicts.every(verdict => verdict.status === "pass"));
  assert.deepEqual(s.faults, []);
  console.log(`[xlsx I/O ${locale}] inline formatting and both round trips passed`);
} catch (error) {
  await s.shot("failure");
  throw error;
} finally {
  await s.browser.close();
}
