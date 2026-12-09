import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
await x.page.addInitScript(() => {
  const T = globalThis.__lat = { ev: [], on: false };
  const W = Worker.prototype.postMessage;
  const lens = () => [...document.querySelectorAll("[data-tree-window-key]")].filter(e => /loadCase4:live|combination3:uls/.test(e.getAttribute("data-tree-window-path") || e.getAttribute("data-tree-window-key") || "")).map(e => (e.getAttribute("data-tree-window-key")||"").slice(-12) + "=" + e.getAttribute("data-tree-window-length") + "/dom" + e.querySelectorAll("[data-tree-window-row]").length).join(" ");
  Worker.prototype.postMessage = function (m, ...a) {
    const ev = m?.events?.[0];
    if (T.on && m?.kind === "turn") {
      let asks = "";
      if (ev?.payload?.viewState) { const s = Buffer_from(ev.payload.viewState); asks = [...s.matchAll(/nodeKey\x06(.)\x07\x06offset\x04(.)\x07\x04open\x02(.)\x07\x04rows\x04(.)/gs)].map(q => q[1].charCodeAt(0) + ":" + q[2].charCodeAt(0) + "+" + q[4].charCodeAt(0)).join(" "); }
      T.ev.push([Math.round(performance.now()), "T", ev?.kind ?? "-", asks, "| DOM " + lens()]);
    }
    return Reflect.apply(W, this, [m, ...a]);
  };
  const Buffer_from = u => Array.from(u).map(b => String.fromCharCode(b)).join("");
  let last = "";
  const poll = () => { if (T.on) { const l = lens(); if (l !== last) { last = l; T.ev.push([Math.round(performance.now()), "DOMCHANGE", l]); } } setTimeout(poll, 8); };
  poll();
});
try {
  console.log("boot", await x.boot(150000));
  await x.page.waitForTimeout(1500);
  await x.page.evaluate(() => { __lat.ev = []; __lat.on = true; });
  await x.page.waitForTimeout(900);
  const ev = await x.page.evaluate(() => __lat.ev); const t0 = ev[0][0];
  for (const e of ev.slice(0, 40)) console.log([e[0] - t0, ...e.slice(1)].join(" "));
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
