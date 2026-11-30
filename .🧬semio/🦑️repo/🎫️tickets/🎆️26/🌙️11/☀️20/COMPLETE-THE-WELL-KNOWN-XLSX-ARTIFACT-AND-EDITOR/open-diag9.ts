import {session, matrix} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const serve = "http://127.0.0.1:6073/";
const s = await session("en", serve, join(import.meta.dir, "🗑️generated/open/diag"));
const {page} = s;
page.on("console", m => { const t = m.text(); if (/save|natural|refus|warn/i.test(t) && !/typed-operation|DevTools|dev ·/.test(t)) console.log("C " + m.type() + " " + t.slice(0, 300)); });
try {
  await s.boot();
  const r = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  const w = workbook(s);
  await s.page.waitForTimeout(3000);
  const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };
  for (let i = 1; i <= 14; i++) await w.setCell("Calc", `C${i}`, `=SUM(A1:A3)+${i}`, `=SUM(A1:A3)+${i}`);
  await w.setCell("Calc", "A1", "4"); await w.setCell("Calc", "B2", "5");
  const wbi = await w.partIndex("xl/workbook.xml");
  console.log("INSERT", await w.stagedAction("insertSnapshotValue", {path: `/xmlParts/${wbi}/document/root/children/0/children/-`, value: JSON.stringify({kind: "element", name: "sheet", attrs: [{name: "name", value: "Scratch"}], children: []}), valueEncoding: "json"}));
  await page.waitForTimeout(3000);
  console.log("REMOVE", await w.stagedAction("removeSnapshotValue", {path: `/xmlParts/${wbi}/document/root/children/0/children/2`}));
  await page.waitForTimeout(3000);
  await press("Meta+z"); await page.waitForTimeout(3000); await press("Meta+Shift+z"); await page.waitForTimeout(3000);
  const sv0 = await s.download(() => s.clickAction("saveArtifactFile"), join(import.meta.dir, "🗑️generated/open/diag/saved0.xlsx"));
  console.log("SAVE0", sv0.ok);
  await s.closeWindows(r.opened); await s.closeWindows(r.bootstrap);
  {
    const button0 = page.locator("[data-semio-local-document-id]").first();
    await button0.waitFor({state: "visible", timeout: 60_000});
    const before0 = await s.windowIds();
    await button0.click();
    await page.waitForTimeout(8000);
    const again0 = (await s.windowIds()).filter(id => !before0.includes(id));
    console.log("REOPEN", JSON.stringify(again0));
    await s.closeWindows(again0);
  }
  await page.goto(serve); await matrix.awaitBeacon(page, Date.now() + 300_000); await matrix.dismissIntroduction(page);
  const button = page.locator("[data-semio-local-document-id]").first();
  await button.waitFor({state: "visible", timeout: 60_000});
  await button.click();
  await page.waitForTimeout(8000);
  console.log("WINDOWS", JSON.stringify(await s.windowIds()));
  const res = await s.download(() => s.clickAction("saveArtifactFile"), join(import.meta.dir, "🗑️generated/open/diag/resaved.xlsx"));
  console.log("SAVE", JSON.stringify({ok: res.ok, notes: res.notes}));
  const exp = await s.download(() => s.clickAction("exportArtifactDocument"), join(import.meta.dir, "🗑️generated/open/diag/arch.bin"));
  console.log("EXPORT", JSON.stringify({ok: exp.ok, notes: exp.notes}));
  const again = await s.windowIds();
  await s.closeWindows(again);
  for (const wait of [5, 15, 30, 60]) {
    await page.waitForTimeout(wait * 1000);
    const e2 = await s.download(() => s.clickAction("exportArtifactDocument"), join(import.meta.dir, "🗑️generated/open/diag/arch2.bin"));
    console.log("EXPORT-AFTER-CLOSE", wait, JSON.stringify({ok: e2.ok, notes: e2.notes}));
    if (!e2.ok) break;
  }
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
