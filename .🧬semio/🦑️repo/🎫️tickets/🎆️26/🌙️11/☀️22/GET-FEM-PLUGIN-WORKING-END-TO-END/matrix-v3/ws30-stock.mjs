import { chromium } from "playwright";
import { writeFileSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { HOUSE_SOLVE_WAIT_MS } from "./budgets.mjs";
const out = process.argv[2], app = APPS["3d"], browser = await chromium.launch({ headless: true });
const x = new Ctx(app, browser, { shots: "../🗑️generated/ws30/shots" });
await x.init();
await x.page.addInitScript(() => {
  const Native = window.Worker; window.__workers = []; window.__actors = new Set(); window.__replies = [];
  window.Worker = class extends Native { constructor(...a) { super(...a); window.__workers.push(this); this.addEventListener("message", e => { if (e.data && e.data.kind === "result" && String(e.data.requestId).startsWith("probe-")) window.__replies.push(e.data); }); }
    postMessage(m, ...r) { if (m && m.actorId) window.__actors.add(m.actorId); return super.postMessage(m, ...r); } };
});
await x.page.reload();
const lines = []; const t0 = Date.now(); const stamp = () => Math.round((Date.now() - t0) / 1000) + "s";
const keep = (src, m) => { const t = m.text(); if (/\[STOCK\]|stock|exhaust|renew/i.test(t) && !/g3d-probe/.test(t)) lines.push(`${stamp()} ${src} ${m.type()} ${t}`); };
x.page.on("console", m => keep("page", m)); x.page.on("worker", w => w.on("console", m => keep("worker", m)));
const sleep = ms => new Promise(r => setTimeout(r, ms)); const log = s => { lines.push(`${stamp()} NOTE ${s}`); writeFileSync(out, lines.join("\n")); };
try {
  await x.boot(300000); await x.openWorkbench().catch(() => {}); log("booted");
  const r = await x.runAction("setActiveExample", { "example|exampleId|id": "House" }, { timeout: 120000 }); log("house loaded " + r.pass);
  const solved = await x.solved(HOUSE_SOLVE_WAIT_MS, { fresh: 60000 }); log("static solved after ms " + solved + " caption " + JSON.stringify(await x.caption()));
  const attr = async tag => { const v = await x.page.evaluate(async () => { const ids = [...window.__actors]; const res = []; for (const w of window.__workers) for (const actorId of ids) { const requestId = "probe-" + Math.random().toString(36).slice(2); w.postMessage({ kind: "stock-attribution", requestId, actorId }); const t = Date.now(); while (Date.now() - t < 8000) { const hit = window.__replies.find(r => r.requestId === requestId); if (hit) { res.push({ actorId, ok: hit.ok, value: hit.value, error: hit.error }); break; } await new Promise(r => setTimeout(r, 50)); } } return res; }); log(`stock-attribution ${tag}: ` + JSON.stringify(v).slice(0, 6000)); };
  await attr("after static");
  const tasksText = async () => { await x.panel("Tasks", true); await sleep(2000); const t = await x.text(); const k = t.lastIndexOf("Tasks"); const row = t.slice(Math.max(0, k - 40), k + 500).replace(/\n+/g, " | "); await x.panel("Tasks", false); return row; };
  for (const [mode, re, limit, done] of [["Modal", /Modal/, 1800000, /^Mode \d+/], ["Buckling", /Buckling/, 900000, /^Buckling mode \d+/]]) {
    await x.panel("Results", true); await sleep(1500);
    const cb = x.page.getByRole("combobox", { name: "Mode", exact: true }).first(); const pick = await x.chooseOption(cb, re); log("mode " + mode + " " + JSON.stringify(pick));
    const tm = Date.now(); let n = 0, got = false;
    while (Date.now() - tm < limit) { const c = await x.caption(); if (n % 4 === 0) log(`${mode} caption ${JSON.stringify(c)}`); if (done.test(c)) { log(`${mode} RESULT ${c} after ${Math.round((Date.now() - tm) / 1000)} s`); got = true; break; } if (n % 8 === 7) { log(`${mode} TASKS ${await tasksText()}`); await x.panel("Results", true); } n++; await sleep(15000); }
    if (!got) log(`${mode} NOT FINISHED after ${Math.round((Date.now() - tm) / 1000)} s; caption ${JSON.stringify(await x.caption())}; TASKS ${await tasksText()}`);
    await attr("after " + mode);
  }
  log("done");
} catch (e) { log("ERROR " + e.message); } finally { writeFileSync(out, lines.join("\n")); await browser.close(); }
