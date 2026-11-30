import {session, matrix} from "./e2e-harness.ts";
import {workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";
import {join} from "node:path";
const serve = process.argv[2] ?? "http://127.0.0.1:6073/";
const s = await session("en", serve, join(import.meta.dir, "🗑️generated/reopen/grid"));
const {page} = s; const w = workbook(s);
const status = () => page.evaluate(() => ({text: (document.body.innerText.match(/Row: [^\n]*/) ?? [""])[0], rows: [...document.querySelectorAll('[role="grid"][aria-label="Data"] input[aria-label]')].map(e => e.getAttribute("aria-label")).join(","), load: (document.body.innerText.match(/(?:Loading document)[^\n]*/) ?? [""])[0]}));
try {
  await s.boot();
  const o = await s.openViaPicker(budgetWorkbook(), "Budget.xlsx");
  await page.waitForTimeout(3000);
  await w.setCell("Data", "A5", "Tax");
  console.log("BEFORE", JSON.stringify(await status()), await w.value("Data", "A5"));
  const kept = await page.evaluate(() => document.querySelector('[data-semio-local-document-id][aria-current="true"]')?.getAttribute("data-semio-local-document-id") ?? null);
  await s.closeWindows(o.opened);
  await page.goto(serve); await matrix.awaitBeacon(page, Date.now() + 300_000); await matrix.dismissIntroduction(page);
  const button = page.locator(`[data-semio-local-document-id=${JSON.stringify(kept)}]`).first();
  await button.waitFor({state: "visible", timeout: 120_000});
  await button.click();
  for (let i = 0; i < 12; i++) { await page.waitForTimeout(3000); console.log("T+" + (i + 1) * 3, JSON.stringify(await status())); }
  await w.openSheet("Data");
  console.log("A5", await w.value("Data", "A5"), JSON.stringify(await status()));
  await page.screenshot({path: join(import.meta.dir, "🗑️generated/reopen/grid/after.png")});
} catch (e) { console.log("ERR", String(e).slice(0, 400)); } finally { await s.browser.close().catch(() => undefined); }
