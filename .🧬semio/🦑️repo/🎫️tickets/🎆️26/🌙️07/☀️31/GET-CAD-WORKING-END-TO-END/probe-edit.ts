import { boot, cad, chromium, out, panelNames, session, join, timings } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Edit probe: runs Add Object through the palette and logs timestamps of the tree count over 60 s, the dialogs and History and Tasks panel texts, to tell a slow commit from a lost command.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {}, t0 = Date.now(), at = () => Date.now() - t0;
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
report.timings = timings;
const before = await c.treeCount(); report.before = before;
await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p"); await page.waitForTimeout(800);
await page.keyboard.type("Add Object"); await page.waitForTimeout(600);
const sent = at(); await page.keyboard.press("Enter");
report.afterEnterDialogs = await (async () => { await page.waitForTimeout(1200); return page.getByRole("dialog").evaluateAll(nodes => nodes.map(node => (node as HTMLElement).innerText.slice(0, 500))); })();
await page.screenshot({ path: join(out, "probe-edit-0.png") });
const series: [number, number][] = [];
for (let i = 0; i < 60; i++) { series.push([at() - sent, await c.treeCount()]); if (series.at(-1)![1] !== before) break; await page.waitForTimeout(1000); }
report.series = series;
for (const panel of ["History", "Tasks"]) {
  try { await page.getByRole("button", { name: panel, exact: true }).first().click({ timeout: 5000 }); await page.waitForTimeout(800); report[panel] = await page.evaluate(() => document.body.innerText.slice(-1500)); } catch (error) { report[panel] = String(error).slice(0, 200); }
}
await page.screenshot({ path: join(out, "probe-edit-1.png") });
report.faults = s.faults;
await writeFile(join(out, "probe-edit.json"), JSON.stringify(report, null, 2));
await browser.close();
console.log("probe-edit done");
