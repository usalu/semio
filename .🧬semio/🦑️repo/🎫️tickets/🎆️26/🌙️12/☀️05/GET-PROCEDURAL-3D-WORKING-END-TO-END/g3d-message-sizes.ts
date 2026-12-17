/** 🔬️ Histogram of structured-clone message sizes crossing the page while the default example converges; usage: bun g3d-message-sizes.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "60");
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.addInitScript(() => {
  const sizes: number[] = []; (window as any).__sizes = sizes; const tally: Record<string, number> = {}; (window as any).__tally = tally; const OW = Worker; (window as any).Worker = class extends OW { constructor(u: any, o?: any) { super(u, o); (this as any).__u = String(u).slice(-50); } };
  const size = (v: any, d = 0): number => { if (v == null || d > 6) return 0; if (v instanceof ArrayBuffer) return v.byteLength; if (ArrayBuffer.isView(v)) return v.byteLength; if (typeof v === "string") return v.length; if (typeof v === "object") { let n = 0; for (const k in v) n += size(v[k], d + 1); return n; } return 8; };
  for (const proto of [Worker.prototype, MessagePort.prototype]) { const o = proto.postMessage; (proto as any).postMessage = function (m: any, ...r: any[]) { try { const z = size(m); sizes.push(z); if (z <= 64) { const key = (proto === Worker.prototype ? "W:" + ((this as any).__u ?? "?") : "P") + ":" + (typeof m === "object" ? JSON.stringify(m).slice(0, 60) : String(m)); tally[key] = (tally[key] ?? 0) + 1; } } catch {} return o.call(this, m, ...r); }; }
});
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
await page.waitForTimeout(seconds * 1000);
const tally: Record<string, number> = await page.evaluate(() => (window as any).__tally); console.log(Object.entries(tally).sort((a, b) => b[1] - a[1]).slice(0, 12));
const sizes: number[] = await page.evaluate(() => (window as any).__sizes);
sizes.sort((a, b) => a - b);
const big = sizes.filter(x => x > 64); console.log("big", big.length, "bigSum", big.reduce((a, b) => a + b, 0), "buckets", [64, 256, 1024, 4096, 16384, 65536, 262144, 1048576].map(t => big.filter(x => x > t).length).join(","));
console.log("messages", sizes.length, "p50", sizes[sizes.length >> 1], "p90", sizes[Math.floor(sizes.length * 0.9)], "p99", sizes[Math.floor(sizes.length * 0.99)], "max", sizes[sizes.length - 1], "sum", sizes.reduce((a, b) => a + b, 0));
await browser.close();
