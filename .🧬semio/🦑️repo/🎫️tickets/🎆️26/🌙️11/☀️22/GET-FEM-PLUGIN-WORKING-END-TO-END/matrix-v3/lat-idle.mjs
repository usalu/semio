import { chromium } from "playwright";
import { writeFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url)); mkdirSync(out, { recursive: true });
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
await x.page.addInitScript(() => {
  const T = globalThis.__lat = { ev: [], stacks: [] };
  const W = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (m, ...a) {
    const k = m?.events?.[0]?.kind; T.ev.push([performance.now(), m?.kind, k ?? ""]);
    if (k === "surface-visible" && T.stacks.length < 3) T.stacks.push(new Error().stack);
    return Reflect.apply(W, this, [m, ...a]);
  };
});
try {
  console.log("boot", await x.boot(240000));
  await x.page.waitForTimeout(3000);
  await x.page.evaluate(() => { __lat.ev = []; __lat.stacks = []; });
  await x.page.waitForTimeout(4000);
  const r = await x.page.evaluate(() => __lat);
  const c = {}; for (const e of r.ev) c[`${e[1]}:${e[2]}`] = (c[`${e[1]}:${e[2]}`] ?? 0) + 1;
  console.log("idle 4s no mouse:", JSON.stringify(c));
  console.log(r.stacks.join("\n----\n"));
} catch (e) { console.log("ERR", e.stack); } finally { await browser.close(); }
