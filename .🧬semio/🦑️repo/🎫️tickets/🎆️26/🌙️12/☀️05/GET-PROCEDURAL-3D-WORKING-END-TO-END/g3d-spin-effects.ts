/** 🔬️ Logs every non-empty guest effect (decoded) and every page-to-guest event after the example settled; usage: bun g3d-spin-effects.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "70");
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.addInitScript(() => {
  const log: unknown[] = []; (window as any).__fx = log; const OW = Worker; let n = 0; const o0 = performance.timeOrigin;
  const show = (o: any, d = 0): any => { if (o instanceof Uint8Array) return "u8:" + new TextDecoder().decode(o.slice(0, 400)).replace(/[^\x20-\x7e]/g, "."); if (typeof o === "bigint") return String(o); if (Array.isArray(o)) return o.slice(0, 8).map(x => show(x, d + 1)); if (o && typeof o === "object") { if (d > 4) return "{..}"; const r: any = {}; for (const k in o) r[k] = show(o[k], d + 1); return r; } if (typeof o === "string") return o.slice(0, 400); return o; };
  (window as any).Worker = class extends OW {
    id: number;
    constructor(u: any, o?: any) { super(u, o); this.id = ++n; const id = this.id; this.addEventListener("message", (e: MessageEvent) => { const d = e.data; if (!d || d.kind !== "result") return; const v = d.value ?? {}; if (Array.isArray(v.effects) && v.effects.length) log.push({ t: Math.round(performance.now()), w: id, dir: "rx", st: v.status?.tag, fx: show(v.effects) }); }); }
    postMessage(m: any, ...r: any[]) { try { if (m && m.kind === "turn" && Array.isArray(m.events) && m.events.length) log.push({ t: Math.round(performance.now()), w: this.id, dir: "tx", ev: show(m.events) }); } catch {} return super.postMessage(m, ...r); }
  } as any;
});
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.evaluate(() => { (window as any).__fx.length = 0; });
await page.locator("[id='framework.panel.artifact']").click();
const t0 = await page.evaluate(() => Math.round(performance.now()));
await page.waitForTimeout(seconds * 1000);
const fx = await page.evaluate(() => (window as any).__fx);
for (const x of fx) console.log(x.t - t0, JSON.stringify(x).slice(0, 1500));
await browser.close();
