/** 🔁 Dumps the turn results after one wheel in an editor. Usage: node cam-turns2.mjs <outdir> <app> */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "3d"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  globalThis.__r = { on: false, rows: [] }; const W = Worker.prototype.postMessage, wk = new WeakSet();
  const ser = v => JSON.stringify(v, (k, val) => typeof val === "bigint" ? String(val) : ArrayBuffer.isView(val) ? `u8[${val.length}]` : val);
  Worker.prototype.postMessage = function (m, ...a) { if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { if (__r.on) __r.rows.push([performance.now(), "<-", ser(e.data).slice(0, 1800)]); }); } if (__r.on) __r.rows.push([performance.now(), "->", ser(m).slice(0, 700)]); return Reflect.apply(W, this, [m, ...a]); };
});
try {
  await x.boot(300000); await x.solved(60000).catch(() => {}); await x.stable(x.app.modelClip, 8000, 150); await sleep(3000);
  await x.page.mouse.move(...x.app.wheel); await sleep(300);
  await x.page.evaluate(() => { __r.rows = []; __r.on = true; }); const [wx, wy] = x.app.wheel; await x.page.mouse.down({ button: "middle" }); for (let i = 1; i <= 8; i++) await x.page.mouse.move(wx + i * 8, wy + i * 3); await x.page.mouse.up({ button: "middle" }); for (let i = 0; i < 3; i++) await x.page.mouse.wheel(0, i % 2 ? 120 : -120); await sleep(600); await x.page.evaluate(() => { __r.rows.push([performance.now(), "--", "end of inputs"]); }); await sleep(2500);
  const rows = await x.page.evaluate(() => __r.rows); writeFileSync(`${out}/rows.txt`, rows.map(r => `${r[0].toFixed(0)} ${r[1]} ${r[2]}`).join("\n")); console.log(rows.length);
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
