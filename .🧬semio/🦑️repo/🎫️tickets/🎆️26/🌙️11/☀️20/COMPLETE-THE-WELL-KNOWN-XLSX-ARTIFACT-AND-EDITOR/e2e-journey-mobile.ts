import assert from "node:assert/strict";
import {join} from "node:path";

export const mobileDevice = {viewport: {width: 412, height: 915}, isMobile: true, hasTouch: true} as const;

const [serve] = process.argv.slice(2);
const run = `journey-mobile-${Date.now()}-${process.pid}`;

if (import.meta.main) {
  assert.ok(serve, "Expected the URL of a shell serving the current Office component");
  const [{session}, {near, oracle, workbook}, {budgetWorkbook}] = await Promise.all([
    import("./e2e-harness.ts"), import("./e2e-workbook.ts"), import("./e2e-fixture.ts"),
  ]);
  for (const locale of ["en", "de"] as const) {
    const out = join(import.meta.dir, "🗑️generated", "e2e", run, locale);
    const s = await session(locale, serve, out, {channel: "chromium", args: ["--disable-gpu"]}, mobileDevice);
    const editor = workbook(s);
    const savedPath = join(out, "saved.xlsx");
    const localized = (text: string) => locale === "de" ? text.replace(".", ",") : text;
    try {
      await s.boot();
      assert.ok(await s.page.evaluate(() => window.innerWidth < 520 && navigator.maxTouchPoints > 0), "Expected a narrow touch worksheet");
      const opened = await s.openViaPicker(budgetWorkbook(true), "Budget.xlsx");
      assert.ok(opened.opened.length, JSON.stringify(opened.notes));
      await s.page.locator('[id="mode-dock-tab-root-framework.window.table"]').tap();
      assert.equal(await s.waitFor(60_000, async () => (await editor.value("Data", "A1")) !== null) !== null, true);
      assert.ok(await editor.setCell("Data", "B3", localized("400"), "400"));
      assert.ok(await editor.setCell("Data", "E5", "temporary"));
      await s.clickAction("undo");
      assert.ok(await s.waitFor(20_000, async () => (await editor.value("Data", "E5")) === ""), "Undo through the action did not clear E5");
      await s.clickAction("redo");
      assert.ok(await s.waitFor(20_000, async () => (await editor.value("Data", "E5")) === "temporary"), "Redo through the action did not restore E5");
      const saved = await s.download(() => s.clickAction("saveArtifactFile"), savedPath);
      assert.ok(saved.ok, JSON.stringify(saved.notes));
      assert.deepEqual(s.faults, []);
      const officeDigest = await s.verifyOfficePublication();
      if (officeDigest) console.log(`XLSX mobile browser ${locale} Office core SHA-256 ${officeDigest}`);
    } catch (error) {
      await s.shot("journey-mobile-failed");
      throw error;
    } finally {
      await s.browser.close();
    }
    const savedWorkbook = oracle(savedPath);
    const cells = savedWorkbook.sheets.Data.cells;
    assert.equal(cells.B3.value, 400);
    assert.equal(cells.E5.value, "temporary");
    assert.equal(cells.B4.value, "=SUM(B2:B3)");
    assert.equal(cells.B4.cached, 1600.5);
    assert.ok(near(savedWorkbook.recalculated["DATA!B4"], 1600.5));
    console.log(`XLSX mobile browser ${locale} opened, edited, undid, redid and saved the workbook`);
  }
}
