import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** ⏱️ Latency probe: runs Add Object (click) then Add Object (Enter) and Duplicate, each from a fresh baseline, polling the tree count every 500 ms for 60 s with timestamps and noting dialogs, to tell slow commits from lost commands.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
const watch = async (label: string, run: () => Promise<void>) => {
  const from = await c.treeCount(), t0 = Date.now(); await run(); const series: [number, number][] = [];
  for (let i = 0; i < 120; i++) { const n = await c.treeCount(); series.push([Date.now() - t0, n]); if (n !== from) break; await page.waitForTimeout(500); }
  report[label] = { from, series: series.slice(-3), first: series[0], ms: series.at(-1)![0], changed: series.at(-1)![1] !== from, dialogs: await page.getByRole("dialog").count() };
  await page.waitForTimeout(1500);
};
const nudge = async (label: string, how: () => Promise<void>) => {
  const from = await c.treeCount(); await c.palette("Add Object"); const t0 = Date.now(); const series: [number, number][] = [];
  for (let i = 0; i < 30; i++) { await page.waitForTimeout(1000); series.push([Date.now() - t0, await c.treeCount()]); if (series.at(-1)![1] !== from) break; if (i === 4) await how(); }
  report[label] = { from, nudgeAtMs: 5000, series: series.filter((_, i) => i % 3 === 0 || i === series.length - 1), changed: series.at(-1)![1] !== from };
};
await nudge("click-then-idle-then-mousemove", () => page.mouse.move(900, 500, { steps: 3 }));
await nudge("click-then-shift", () => page.keyboard.press("Shift"));
await nudge("click-then-clickcanvas", () => page.mouse.click(1300, 300));
report.faults = s.faults;
await writeFile(join(out, "probe-latency.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-latency done");
