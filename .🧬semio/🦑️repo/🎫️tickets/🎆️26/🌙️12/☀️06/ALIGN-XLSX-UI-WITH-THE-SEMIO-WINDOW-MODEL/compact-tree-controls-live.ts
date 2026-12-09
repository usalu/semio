/** 📏️ Live probe of the XLSX navigator's worksheet row at forced window widths: label, rename input and remove button geometry, caption state.
 * Usage: `bun compact-tree-controls-live.ts [en|de] [--url=http://localhost:6272/]`. Writes `🗑️generated/compact-controls/live-<locale>.json`. */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { matrix, session } from "./xlsx-window-model-harness.ts";

const args = process.argv.slice(2);
const url = args.find(arg => arg.startsWith("--url="))?.slice("--url=".length) ?? "http://localhost:6272/";
const locale = (args.find(arg => arg === "en" || arg === "de") ?? "en") as "en" | "de";
const out = join(import.meta.dir, "🗑️generated", "compact-controls");
mkdirSync(out, { recursive: true });
const s = await session(locale, url, out);
const { page, waitFor } = s;
try {
  await s.boot();
  const row = page.locator('[data-ui-node-key="xlsx-sheets"] [role="treeitem"]').first();
  const ready = await waitFor(150_000, async () => (await row.locator("input").count()) > 0);
  if (!ready) throw new Error("the navigator row with a rename input never appeared");
  const measure = () => row.evaluate((item: Element) => {
    const box = (element: Element | null) => { const rect = element?.getBoundingClientRect(); return rect ? { x: Math.round(rect.x), w: Math.round(rect.width * 10) / 10, h: Math.round(rect.height * 10) / 10 } : null; };
    const control = item.querySelector('[data-slot="tree-item-control"]');
    const button = item.querySelector('[data-slot="button-group-item"]');
    const label = item.querySelector('[data-slot="tree-label"]');
    const input = item.querySelector("input");
    const clip = control?.getBoundingClientRect();
    const buttons = [...item.querySelectorAll('[data-slot="button-group-item"]')].map(candidate => { const rect = candidate.getBoundingClientRect(); return { name: candidate.getAttribute("aria-label"), title: candidate.getAttribute("title"), w: Math.round(rect.width * 10) / 10, visible: !!clip && rect.right <= clip.right + 0.5 && rect.left >= clip.left - 0.5, caption: !!candidate.querySelector('[data-slot="inline-label"]') && getComputedStyle(candidate.querySelector('[data-slot="inline-label"]')!).display !== "none" }; });
    return { captions: control?.getAttribute("data-captions") ?? null, column: box(control), label: box(label), input: box(input), button: box(button), buttons };
  });
  const results: Record<string, unknown> = {};
  for (const width of [205, 260, 330, 480, 760]) {
    await page.evaluate(w => {
      const owner = document.querySelector('[data-ui-node-key="xlsx-sheets"]')?.closest('[data-slot="window"]') as HTMLElement | null;
      if (owner) { owner.style.width = `${w}px`; owner.style.flex = `0 0 ${w}px`; owner.style.maxWidth = `${w}px`; }
    }, width);
    await page.waitForTimeout(800);
    results[String(width)] = await measure();
    console.log(`[compact ${locale}] ${width}px`, JSON.stringify(results[String(width)]));
    await page.screenshot({ path: join(out, `live-${locale}-${width}.png`) }).catch(() => undefined);
  }
  writeFileSync(join(out, `live-${locale}.json`), JSON.stringify(results, null, 2));
} finally {
  await s.browser?.close?.().catch?.(() => undefined);
}
process.exit(0);
