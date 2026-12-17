import assert from "node:assert/strict";
import { join } from "node:path";
import { root, session } from "./e2e-harness.ts";
import { oracle, workbook } from "./e2e-workbook.ts";

const [serve, mode] = process.argv.slice(2);
const mobile = mode === "--mobile";
assert.ok(serve, "Expected the URL of a shell serving the current Office component");
const input = await Bun.file(join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️formula-cache/📊️workbook.xlsx")).bytes();

for (const locale of ["en", "de"] as const) {
  const out = join(import.meta.dir, "🗑️generated", "e2e", mobile ? "cell-presentation-mobile" : "cell-presentation", locale);
  const device = mobile ? {viewport: {width: 412, height: 915}, isMobile: true, hasTouch: true} : undefined;
  const s = await session(locale, serve, out, { channel: "chromium", args: ["--disable-gpu"] }, device);
  const editor = workbook(s);
  const localized = locale === "de" ? "5,5" : "5.5";
  const cell = s.page.getByRole("grid", { name: "Data", exact: true })
    .getByRole("textbox", { name: "B1", exact: true }).first();
  const expectCell = async (value: string) => {
    assert.ok(await s.waitFor(30_000, async () => await cell.inputValue({ timeout: 1_000 }).catch(() => null) === value), `Expected Data!B1 to show ${JSON.stringify(value)}`);
  };
  const activateCell = () => mobile ? cell.tap() : cell.focus();
  try {
    await s.boot();
    if (mobile) {
      assert.ok(await s.page.evaluate(() => window.innerWidth < 520 && navigator.maxTouchPoints > 0), "Expected a narrow touch worksheet");
    }
    const opened = await s.openViaPicker(input, "Imported formulas.xlsx");
    assert.ok(opened.opened.length, JSON.stringify(opened.notes));
    if (mobile) await s.page.locator('[id="mode-dock-tab-root-framework.window.table"]').tap();
    await expectCell("3");
    await activateCell();
    await expectCell("=MEDIAN(A1:A3)");
    await cell.blur();
    await expectCell("3");
    assert.ok(await editor.setCell("Data", "A2", localized));
    await expectCell(localized);
    await activateCell();
    await expectCell("=MEDIAN(A1:A3)");
    await cell.blur();
    const savedPath = join(out, "displayed.xlsx");
    const saved = await s.download(() => s.clickAction("saveArtifactFile"), savedPath);
    assert.ok(saved.ok, JSON.stringify(saved.notes));
    const cells = oracle(savedPath).sheets.Data.cells;
    assert.equal(cells.B1.value, "=MEDIAN(A1:A3)");
    assert.equal(cells.B1.cached, 5.5);
    assert.deepEqual(s.faults, []);
    console.log(`XLSX ${mobile ? "mobile" : "desktop"} browser ${locale} displayed cached results and preserved the editable formula`);
  } catch (error) {
    await s.shot("cell-presentation-failed");
    throw error;
  } finally {
    await s.browser.close();
  }
}
