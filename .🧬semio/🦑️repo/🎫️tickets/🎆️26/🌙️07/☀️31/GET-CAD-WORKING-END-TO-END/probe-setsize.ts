import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Tree total probe: records the tree rows' stamped totals (aria-setsize, aria-posinset, data attributes carrying totals) and the rendered row count before and after Add Object (Enter path), polling for 30 s.
 * Usage: through `browser-turn.sh`. Writes `🗑️generated/journey/probe-setsize.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
const read = () => page.evaluate(() => {
  const rows = [...document.querySelectorAll("[role='treeitem']")] as HTMLElement[];
  const attrs = new Set<string>(); for (const row of rows) for (const a of row.getAttributeNames()) if (/total|size|count|pos|level|slice|window/iu.test(a)) attrs.add(a);
  const sizes = rows.map(row => row.getAttribute("aria-setsize")).filter(Boolean);
  const groups = rows.filter(row => row.dataset.treeGroup === "true").map(row => ({ text: row.innerText.split("\n")[0], size: row.getAttribute("aria-setsize"), pos: row.getAttribute("aria-posinset"), level: row.getAttribute("aria-level"), expanded: row.getAttribute("aria-expanded"), total: row.dataset.treeTotal ?? row.dataset.total ?? null }));
  return { rendered: rows.length, attrs: [...attrs], distinctSetsizes: [...new Set(sizes)], groups: groups.slice(0, 12), first: rows[0]?.outerHTML.slice(0, 500) };
});
await c.stableCount();
report.before = await read();
await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p"); await page.waitForTimeout(800);
await page.keyboard.type("Add Object"); await page.waitForTimeout(800); await page.keyboard.press("Enter");
const series: unknown[] = [];
for (let i = 0; i < 30; i++) { await page.waitForTimeout(1000); const r = await read(); series.push([i + 1, r.rendered, r.distinctSetsizes, r.groups.map(g => `${g.text}:${g.size}`)]); }
report.series = series.filter((_, i) => i % 3 === 2);
report.after = await read();
report.status = await c.statusText();
report.faults = s.faults;
await writeFile(join(out, "probe-setsize.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-setsize done");
