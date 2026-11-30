import {session, matrix} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const serve = process.argv[2] ?? "http://127.0.0.1:6073/";
const edits = Number(process.argv[3] ?? "0");
const reload = (process.argv[4] ?? "reload") === "reload";
const details = Number(process.argv[5] ?? "0");
const out = join(import.meta.dir, "🗑️generated/reopen/probe-" + edits + "-" + details);
const s = await session("en", serve, out);
const {page} = s;
import {appendFileSync} from "node:fs";
const consoleLog = join(import.meta.dir, "🗑️generated/reopen/console-" + edits + ".log");
page.on("console", m => { try { appendFileSync(consoleLog, `${m.type()} ${m.text().slice(0, 600)}\n`); } catch {} });
const w = workbook(s);
const progress = async () => page.evaluate(() => { const m = document.body.innerText.match(/Loading document: (\d+) of (\d+)/); return m ? [Number(m[1]), Number(m[2])] : null; });
const sample = async (label: string, ms: number) => {
  const t0 = Date.now(); let last = ""; 
  while (Date.now() - t0 < ms) { const p = JSON.stringify(await progress()); if (p !== last) { console.log(label, Math.round((Date.now() - t0) / 1000) + "s", p); last = p; } await page.waitForTimeout(250); }
};
try {
  await s.boot();
  const o = await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await page.waitForTimeout(3000);
  for (let i = 0; i < edits; i++) await w.setCell("Data", `E${i + 2}`, String(i + 1));
  const ws = await w.partIndex("xl/worksheets/sheet1.xml");
  for (let i = 0; i < details; i++) console.log("DETAILS", i, await w.editDetails(`/xmlParts/${ws}/document/root/children/2/children/1/children/1/attrs/1/value`, i % 2 === 0 ? "3" : "2"));
  await page.waitForTimeout(2000);
  const kept = await page.evaluate(() => document.querySelector('[data-semio-local-document-id][aria-current="true"]')?.getAttribute("data-semio-local-document-id") ?? null);
  console.log("kept", kept);
  await s.closeWindows(o.opened);
  if (reload) { await page.goto(serve); await matrix.awaitBeacon(page, Date.now() + 300_000); await matrix.dismissIntroduction(page); }
  const button = page.locator(`[data-semio-local-document-id=${JSON.stringify(kept)}]`).first();
  await button.waitFor({state: "visible", timeout: 120_000});
  const before = await s.windowIds();
  await button.click();
  await sample("load", 90_000);
  console.log("WINDOWS", JSON.stringify((await s.windowIds()).filter(id => !before.includes(id))));
  const res = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "resaved.xlsx"));
  console.log("SAVE", JSON.stringify({ok: res.ok, notes: res.notes}));
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
