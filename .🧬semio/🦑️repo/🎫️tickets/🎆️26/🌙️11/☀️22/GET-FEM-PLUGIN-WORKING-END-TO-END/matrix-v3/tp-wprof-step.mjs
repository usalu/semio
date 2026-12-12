import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/tp/", import.meta.url));
const app = { ...APPS[process.env.LAT_APP ?? "3d"] };
const browser = await chromium.launch({ args: ["--remote-debugging-port=9335"] });
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
const ver = await (await fetch("http://127.0.0.1:9335/json/version")).json();
const ws = new WebSocket(ver.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
let id = 0; const pend = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id && pend.has(m.id)) { pend.get(m.id)(m); pend.delete(m.id); } };
const send = (method, params = {}, sessionId) => new Promise(r => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params, sessionId })); });
try {
  console.log("boot", await x.boot(150000));
  await x.toSummary(); await x.page.waitForTimeout(1500);
  await x.panel("Results", true); await x.page.waitForTimeout(2000); const btn = x.page.locator('[id$="-play-results.transport.forward"]').first(); await btn.click(); await x.page.waitForTimeout(3000); await btn.click(); await x.page.waitForTimeout(3000);
  const { result } = await send("Target.getTargets");
  const w = (result.targetInfos).filter(t => t.type === "worker" || t.type === "dedicated_worker");
  console.log("workers", w.map(t => t.type + " " + t.url.slice(-40)).join(" | "));
  const sess = [];
  for (const t of w) { const r = await send("Target.attachToTarget", { targetId: t.targetId, flatten: true }); sess.push(r.result.sessionId); }
  for (const s of sess) { await send("Profiler.enable", {}, s); await send("Profiler.setSamplingInterval", { interval: 300 }, s); await send("Profiler.start", {}, s); }
  await btn.click();
  await x.page.waitForTimeout(3500);
  for (const [k, s] of sess.entries()) {
    const { result: r } = await send("Profiler.stop", {}, s); const profile = r.profile; const self = new Map(); const cat = new Map(); const bucket = n => /wasm-function/.test(n.callFrame.functionName) ? "wasm" : /semio_hub_fem_component\.js/.test(n.callFrame.url) ? "jco-glue" : /clocks/.test(n.callFrame.url) ? "clocks.js" : n.callFrame.functionName === "(idle)" ? "idle" : n.callFrame.functionName === "(garbage collector)" ? "gc" : "other:" + n.callFrame.url.split("/").slice(-1)[0].slice(0, 30); const byId = new Map(profile.nodes.map(n => [n.id, n])); let tot = 0;
    profile.samples.forEach((sid, i) => { const n = byId.get(sid); const kf = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-1)[0].slice(0, 40)}:${n.callFrame.lineNumber}:${n.callFrame.columnNumber}`; const d = profile.timeDeltas[i] / 1000; tot += d; cat.set(bucket(n), (cat.get(bucket(n)) ?? 0) + d); self.set(kf, (self.get(kf) ?? 0) + d); });
    if (tot - (cat.get("idle") ?? 0) > 100) console.log("CATS", [...cat].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([a, b]) => a + "=" + b.toFixed(0)).join(" "));
    console.log("worker", k, "total ms", tot.toFixed(0));
    console.log([...self].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([f, v]) => `${v.toFixed(0).padStart(6)} ${f}`).join("\n"));
  }
} catch (e) { console.log("ERR", e.stack.slice(0, 400)); } finally { ws.close(); await browser.close(); }
