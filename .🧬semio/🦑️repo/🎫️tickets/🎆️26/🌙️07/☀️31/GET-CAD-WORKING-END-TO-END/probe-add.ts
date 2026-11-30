import { boot, cad, chromium, noticesSeen, out, panelNames, recordNotices, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Add probe 2 (the helper's Add Object, no arguments): total, recorded notices and any new page text for 20 s. Earlier version showed that the plain Enter path highlights Add Node.
 * Add probe: runs `palette("Add Object")` from the shared helper, and records the options, the highlighted row at each ArrowDown step and the stamped total for 20 s, to find why the helper's Add Object does not land while the plain Enter path does.
 * Usage: through `browser-turn.sh`. Writes `🗑️generated/journey/probe-add.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
report.base = await c.stableCount();
await recordNotices(page);
const bodyBefore = await page.evaluate(() => document.body.innerText);
await c.palette("Add Object");
const series: [number, number][] = [];
for (let i = 0; i < 20; i++) { await page.waitForTimeout(1000); series.push([i + 1, await c.treeCount()]); }
report.series = series.filter((_, i) => i % 5 === 4);
report.notices = await noticesSeen(page);
const bodyAfter = await page.evaluate(() => document.body.innerText);
report.textAdded = bodyAfter.split("\n").filter(line => !bodyBefore.includes(line)).slice(0, 20);
report.historyButton = await page.getByRole("button", { name: "History", exact: true }).count();
report.final = await c.treeCount();
report.faults = s.faults;
await writeFile(join(out, "probe-add.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-add done");
