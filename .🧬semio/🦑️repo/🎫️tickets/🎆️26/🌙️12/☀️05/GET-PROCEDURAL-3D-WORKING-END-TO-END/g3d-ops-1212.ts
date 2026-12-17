/** 🔬️ Per typed operation: name, first/last silent trace second and maximum silent unit streak, plus guest busy and more-work sources per second; usage: bun g3d-ops-1212.ts [seconds]; PROBE_OUT dir. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
import { mkdirSync, writeFileSync } from "node:fs";
const seconds = Number(process.argv[2] ?? "45"); const out = process.env.PROBE_OUT ?? "/tmp/ops-1212"; mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=1024"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
let t0 = 0; const ops = new Map<string, { name: string; first: number; last: number; max: number; lines: number }>(); const per = new Map<number, { turns: number; us: number; src: Map<string, number> }>();
page.on("worker", w => w.on("console", m => {
  const t = m.text(); const s = t0 ? (Date.now() - t0) / 1000 : -1; const sec = Math.floor(s);
  let r = /typed-operation silent units=(\d+).*? op (\d+) '(\w+)'/.exec(t);
  if (r) { const o = ops.get(r[2]) ?? { name: r[3], first: s, last: s, max: 0, lines: 0 }; o.last = s; o.max = Math.max(o.max, Number(r[1])); o.lines++; ops.set(r[2], o); return; }
  r = /guest linear memory turn=\d+ .*elapsed_us=(\d+)/.exec(t);
  if (r) { const p = per.get(sec) ?? { turns: 0, us: 0, src: new Map() }; p.turns++; p.us += Number(r[1]); per.set(sec, p); return; }
  r = /more-work streak=\d+ seen=\d+ sources=(\[[^\]]*\])/.exec(t);
  if (r) { const p = per.get(sec) ?? { turns: 0, us: 0, src: new Map() }; p.src.set(r[1], (p.src.get(r[1]) ?? 0) + 1); per.set(sec, p); }
}));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click(); t0 = Date.now();
await page.waitForTimeout(seconds * 1000);
const text = ["OPS id name first last maxSilentUnits lines", ...[...ops.entries()].sort((a, b) => a[1].first - b[1].first).map(([id, o]) => `${id} ${o.name} ${o.first.toFixed(1)} ${o.last.toFixed(1)} ${o.max} ${o.lines}`), "", "PER-SECOND turns busyMs sources", ...[...per.entries()].sort((a, b) => a[0] - b[0]).map(([s, p]) => `${s} ${p.turns} ${Math.round(p.us / 1000)} ${JSON.stringify([...p.src.entries()].sort((a, b) => b[1] - a[1]).slice(0, 3))}`)].join("\n");
writeFileSync(`${out}/ops.txt`, text + "\n"); console.log(text);
await browser.close(); process.exit(0);
