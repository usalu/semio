import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Edit probe 2: times Duplicate, Delete and a gumball drag after selecting a real object row, polling the tree for 60 s with timestamps, and records the Inspection position text and screenshots.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
const poll = async (label: string, from: number, run: () => Promise<void>) => {
  const t0 = Date.now(); await run(); const series: [number, number][] = [];
  for (let i = 0; i < 60; i++) { const n = await c.treeCount(); series.push([Date.now() - t0, n]); if (n !== from) break; await page.waitForTimeout(1000); }
  report[label] = series;
};
await c.objectItems().first().click(); await page.waitForTimeout(1500);
report.selected = { first: await c.objectItems().first().innerText(), selectedAttr: await c.objectItems().first().getAttribute("aria-selected"), status: await c.statusText() };
await page.screenshot({ path: join(out, "probe-edit2-sel.png") });
let n = await c.treeCount(); report.base = n;
await poll("duplicate", n, () => c.palette("Duplicate Object"));
n = await c.treeCount();
await c.objectItems().first().click(); await page.waitForTimeout(800);
await poll("delete", n, () => c.palette("Delete Object"));
await c.openPanel("Inspection"); await page.waitForTimeout(800);
report.inspection = await page.evaluate(() => document.body.innerText.slice(-900));
await c.objectItems().first().click(); await page.waitForTimeout(1200);
report.inspectionSelected = await page.evaluate(() => document.body.innerText.slice(-900));
await page.screenshot({ path: join(out, "probe-edit2-insp.png") });
report.faults = s.faults;
await writeFile(join(out, "probe-edit2.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-edit2 done");
