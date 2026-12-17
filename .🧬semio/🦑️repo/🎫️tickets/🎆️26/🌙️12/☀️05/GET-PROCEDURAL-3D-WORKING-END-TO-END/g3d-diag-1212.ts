/** 🔬️ Samples the guest's runtime diagnostics (more-work sources, silent gates, typed-operation lines) in early, mid and idle phases; usage: bun g3d-diag-1212.ts [seconds]; PROBE_OUT dir. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
import { mkdirSync, writeFileSync } from "node:fs";
const seconds = Number(process.argv[2] ?? "45"); const out = process.env.PROBE_OUT ?? "/tmp/diag-1212"; mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=1024"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const t0 = { v: 0 }; const lines: string[] = []; const counts = new Map<string, number>(); const phase = (s: number) => (s < 0 ? "pre" : s < 12 ? "A" : s < 20 ? "B" : s < 32 ? "C" : "idle");
const kinds = [/more-work streak=\d+ seen=\d+ sources=(\S+)/, /typed-operation (silent|continuation)[^\n]{0,260}/, /guest linear memory turn=\d+[^\n]{0,200}/, /reactor more-work streak ended[^\n]*/];
const perPhase = new Map<string, number>(); const sampled = new Map<string, number>();
page.on("worker", w => w.on("console", m => {
  const t = m.text(); const s = (Date.now() - t0.v) / 1000; const ph = phase(t0.v ? s : -1);
  for (const [i, k] of kinds.entries()) { const r = k.exec(t); if (!r) continue; const key = `${ph}:${i}:${i === 0 ? r[1] : ""}`; counts.set(key, (counts.get(key) ?? 0) + 1); const sk = `${ph}:${i}`; const n = sampled.get(sk) ?? 0; if (n < 6 || (i === 0 && n < 6)) { sampled.set(sk, n + 1); lines.push(`[${s.toFixed(1)}s ${ph} w] ${t.slice(0, 900)}`); } return; }
}));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click(); t0.v = Date.now();
await page.waitForTimeout(seconds * 1000);
writeFileSync(`${out}/diag.txt`, lines.join("\n") + "\n\nCOUNTS\n" + [...counts.entries()].sort().map(([k, v]) => `${k} ${v}`).join("\n") + "\n");
console.log([...counts.entries()].sort().map(([k, v]) => `${k} ${v}`).join("\n"));
await browser.close(); process.exit(0);
