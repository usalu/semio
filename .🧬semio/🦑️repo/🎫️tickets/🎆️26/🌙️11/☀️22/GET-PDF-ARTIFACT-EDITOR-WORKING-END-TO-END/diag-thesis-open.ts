import { join } from "node:path";
import { chromium, root, session } from "./journey-kit.ts";

/** 🔬️ Thesis open profile: long tasks, 50 ms heartbeat gaps, progress bands and open notice every 5 s while the 1550-page thesis opens.
 * Usage: `PDF_PANE_URL=http://127.0.0.1:6285/ bun diag-thesis-open.ts [en-US|de-DE]` from the workspace root. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
const browser = await chromium.launch({ args: ["--in-process-gpu"] });
const pane = await session(browser, (process.argv[2] ?? "en-US") as "en-US" | "de-DE", "diag-thesis-open");
pane.page.on("console", message => { if (message.text().startsWith("[dg]")) console.log(message.text()); });
await pane.page.evaluate(() => {
  const state = { longTasks: [] as number[][], gaps: [] as number[][], last: performance.now() };
  new PerformanceObserver(list => { for (const entry of list.getEntries()) state.longTasks.push([Math.round(entry.startTime), Math.round(entry.duration)]); }).observe({ entryTypes: ["longtask"] });
  setInterval(() => { const now = performance.now(); const gap = now - state.last; state.last = now; if (gap > 250) state.gaps.push([Math.round(now - gap), Math.round(gap)]); }, 50);
  Object.assign(globalThis, { __diag: state });
});
const t0 = Date.now();
const stamp = () => `${((Date.now() - t0) / 1000).toFixed(0)}s`;
let done = false;
const open = pane.open(thesis, 900_000).then(result => { done = true; console.log(stamp(), "OPEN", JSON.stringify(result)); });
while (!done || Date.now() - t0 < 5_000) {
  await new Promise(resolve => setTimeout(resolve, 5_000));
  const sample = await Promise.race([pane.page.evaluate(() => {
    const d = (globalThis as any).__diag;
    const long = d.longTasks.splice(0), gaps = d.gaps.splice(0);
    const bars = [...document.querySelectorAll("progress")].filter(item => item.getClientRects().length > 0).map(item => `${item.getAttribute("aria-label")}=${item.getAttribute("value")}/${item.getAttribute("max")}`);
    return { now: Math.round(performance.now()), longCount: long.length, longMaxMs: Math.max(0, ...long.map(entry => entry[1])), longSumMs: long.reduce((sum, entry) => sum + entry[1], 0), gapMax: Math.max(0, ...gaps.map(entry => entry[1])), gapSum: gaps.reduce((sum, entry) => sum + entry[1], 0), bars };
  }), new Promise(resolve => setTimeout(() => resolve("EVAL-BLOCKED>20s"), 20_000))]);
  console.log(stamp(), JSON.stringify(sample));
}
await open;
await browser.close();
