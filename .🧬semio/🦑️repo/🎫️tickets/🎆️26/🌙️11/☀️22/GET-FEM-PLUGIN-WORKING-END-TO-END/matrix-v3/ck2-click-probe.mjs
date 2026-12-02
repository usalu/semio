import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/ckp2/click-probe", import.meta.url).pathname.slice(1); mkdirSync(out + "/shots", { recursive: true });
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.page.addInitScript(() => { try { } catch {} window.__pm = []; const wrap = (proto, name) => { const o = proto[name]; proto[name] = function (m, ...r) { try { window.__pm.push([Math.round(performance.now()), name, (typeof m === "string" ? m : JSON.stringify(m, (k, v) => typeof v === "string" && v.length > 80 ? v.slice(0, 80) : v)).slice(0, 220)]); } catch {} return o.call(this, m, ...r); }; }; wrap(Worker.prototype, "postMessage"); wrap(MessagePort.prototype, "postMessage"); }); await x.boot(240000);
  const sl = ms => x.page.waitForTimeout(ms);
  const noisy = /\[vite\]|llat retire|typed-operation slots/;
  const rowId = `[id="panel:framework.panel.history/framework.history.checkoutCheckpoint"]`, runId = `[id="panel:framework.panel.history/framework.history.checkoutCheckpoint/framework.history.checkoutCheckpoint.run"]`;
  await x.panel("Artifact", true);
  if (process.argv[3] === "alt") { await x.runAction("addNode", { x: 3, y: 3, z: 0 }, { verify: { pre: async () => 0, post: async () => true } }); await sl(2500); await x.runAction("commitCheckpoint", {}); await sl(2500); console.log("createAlt", (await x.runAction("createAlternative", {})).observed); await sl(3500); await x.panel("Artifact", true); }
  await x.runAction("addNode", { x: 5, y: 5, z: 0 }, { verify: { pre: async () => 0, post: async () => true } }); await sl(2500); await x.panel("Artifact", true);
  await x.runAction("commitCheckpoint", {}); await sl(2500); await x.panel("Artifact", true);
  const n0 = await x.groupCount("Nodes"); console.log("n0", n0);
  await x.runAction("addNode", { x: 7, y: 7, z: 0 }, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === n0 + 1 }, timeout: 60000 });
  console.log("edited nodes", await x.groupCount("Nodes"));
  if (process.argv[4] === "conv") { const ms = await x.solved(300000); console.log("solved after", ms, "ms; caption", JSON.stringify(await x.caption())); }
  await x.panel("History", true);
  await x.page.evaluate(() => { window.__ev = []; for (const t of ["pointerdown","mousedown","mouseup","click"]) document.addEventListener(t, e => { const el = e.target; window.__ev.push([Math.round(performance.now()), t, el?.tagName, el?.id?.slice(-60), el?.isConnected]); }, true); window.__repl = []; new MutationObserver(ms => { for (const m of ms) for (const n of m.removedNodes) if (n.id && /checkoutCheckpoint/.test(n.id)) window.__repl.push([Math.round(performance.now()), "removed", n.id.slice(-50)]); for (const n of []) {} }).observe(document.body, { childList: true, subtree: true }); });
  const info = async () => x.page.evaluate(([r, u]) => { const row = document.querySelector(r), run = document.querySelector(u); const b = e => e ? JSON.stringify(e.getBoundingClientRect()) : null; return { row: !!row, rowAria: row?.getAttribute("aria-disabled"), run: !!run, runTag: run?.tagName, runDisabled: run?.disabled, rowRect: b(row), runRect: b(run), rowHtml: row?.outerHTML.slice(0, 200), top: row ? (() => { const r2 = row.getBoundingClientRect(); const el = document.elementFromPoint(r2.x + r2.width / 2, r2.y + r2.height / 2); return el?.tagName + "#" + (el?.id ?? "") + "." + (el?.getAttribute("data-slot") ?? ""); })() : null }; }, [rowId, runId]);
  console.log("info", JSON.stringify(await info()));
  const mark = x.mark();
  const step = async (name, fn) => { const m = x.mark(); await fn(); for (const w of [1500, 3000, 6000]) { await sl(w); await x.panel("Artifact", true); const n = await x.groupCount("Nodes"); console.log(name, "+", w, "nodes", n); if (n === n0) break; await x.panel("History", true); } console.log(name, "posts", JSON.stringify(await x.page.evaluate(() => { const t = window.__ev?.find(e => e[1] === "click")?.[0] ?? 0; return window.__pm.filter(p => p[0] >= t).slice(0, 12); }))); console.log(name, "events", JSON.stringify(await x.page.evaluate(() => ({ ev: window.__ev, repl: window.__repl, now: Math.round(performance.now()) })))); console.log(name, "toasts", JSON.stringify(await x.page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert],[aria-live]")].map(e => e.textContent).filter(Boolean)))); console.log(name, "logs", JSON.stringify(x.logs.slice(m).filter(l => !noisy.test(l.text)).map(l => l.type + " " + l.text.slice(0, 260)).slice(0, 60))); };
  await step("row-click", async () => { await x.page.locator(rowId).first().click({ timeout: 8000 }); const seen = new Set(); for (let i = 0; i < 25; i++) { for (const t of await x.page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert],[aria-live],[data-sonner-toast],[class*=toast],[class*=notice]")].map(e => e.textContent?.trim()).filter(Boolean))) seen.add(t.slice(0, 160)); await sl(200); } console.log("notices", JSON.stringify([...seen])); });
  if ((await x.groupCount("Nodes")) !== n0) { await x.panel("History", true); await sl(500); await step("run-click", async () => { await x.page.locator(runId).first().click({ timeout: 8000 }); }); }
  await x.panel("History", true); await sl(500);
  console.log("final", JSON.stringify(await x.page.evaluate(() => (document.querySelector("[id*='framework.panel.history']")?.closest("[role=tree],[role=region],div")?.innerText ?? "").replace(/\n+/g, "|").slice(0, 400))));
  await x.shot("click");
} finally { await browser.close(); }
