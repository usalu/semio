import { join } from "node:path";
import { chromium, root, session } from "./journey-kit.ts";

/** 🔬️ After the thesis open: every `semio.*` User Timing measure of a window, to name what a 3 s refresh turn waits on.
 * Usage: `PDF_PANE_URL=http://127.0.0.1:6286/ bun diag-canvas-turn.ts` from the workspace root. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
const browser = await chromium.launch({ args: ["--in-process-gpu"] });
const pane = await session(browser, "en-US", "diag-canvas-turn");
const t0 = Date.now();
console.log("open", JSON.stringify(await pane.open(thesis, 1_200_000)), Math.round((Date.now() - t0) / 1000), "s");
const from = await pane.page.evaluate(() => performance.now());
await Bun.sleep(Number(process.env.WINDOW_S ?? 20) * 1000);
const rows = await pane.page.evaluate((from) => (performance.getEntriesByType("measure") as PerformanceMeasure[]).filter(entry => entry.startTime >= from - 4000).map(entry => [entry.name, Math.round(entry.startTime - from), Math.round(entry.duration), JSON.stringify(entry.detail ?? null).slice(0, 900)]), from);
for (const row of rows) console.log(row.join(" | "));
await browser.close();
process.exit(0);
