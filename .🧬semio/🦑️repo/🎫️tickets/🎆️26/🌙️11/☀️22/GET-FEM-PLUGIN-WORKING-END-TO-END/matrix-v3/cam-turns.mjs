/** 🔁 Counts guest turns while idle and prints the JS stacks that post them. Usage: node cam-turns.mjs <outdir> <app> [idleMs] */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const [out, key = "3d", idle = "4000"] = process.argv.slice(2); mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS[key], browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  const W = Worker.prototype.postMessage; globalThis.__t = { n: 0, stacks: new Map(), on: false };
  Worker.prototype.postMessage = function (m, ...a) { if (__t.on && m?.kind === "turn") { __t.n++; const s = new Error().stack.split("\n").slice(2, 9).map(l => l.trim().replace(/\?v=\w+/g, "").replace(/https?:\/\/[^/]+\/@fs\/C:\/semio\//, "")).join(" < "); __t.stacks.set(s, (__t.stacks.get(s) ?? 0) + 1); } return Reflect.apply(W, this, [m, ...a]); };
});
try {
  await x.boot(300000); await x.solved(60000).catch(() => {}); await x.stable(x.app.modelClip, 8000, 150); await sleep(3000);
  const phase = async (name, fn) => { await x.page.evaluate(() => { __t.n = 0; __t.stacks.clear(); __t.on = true; }); await fn(); await sleep(Number(idle)); const r = await x.page.evaluate(() => { __t.on = false; return { n: __t.n, stacks: [...__t.stacks] }; }); console.log("==", name, "turns", r.n); for (const [s2, c] of r.stacks.sort((a, b) => b[1] - a[1]).slice(0, 4)) console.log(c, decodeURIComponent(s2).slice(0, 700)); };
  await phase("idle", async () => {});
  await x.page.mouse.move(...x.app.wheel); await sleep(500);
  await phase("wheel", async () => { await x.page.mouse.wheel(0, -300); });
  await phase("drag", async () => { await x.page.mouse.move(600, 600); await x.page.mouse.down({ button: "middle" }); for (let i = 1; i <= 8; i++) { await x.page.mouse.move(600 + i * 10, 600); await sleep(40); } await x.page.mouse.up({ button: "middle" }); });
  const r = { n: 0, stacks: [] }; for (const [s, c] of r.stacks.sort((a, b) => b[1] - a[1]).slice(0, 6)) console.log(c, decodeURIComponent(s).slice(0, 900));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
