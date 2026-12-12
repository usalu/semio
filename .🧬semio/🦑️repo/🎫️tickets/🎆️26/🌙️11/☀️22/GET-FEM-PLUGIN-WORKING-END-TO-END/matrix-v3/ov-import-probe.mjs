/** 🔬 Minimal reproduction of the 3D io.import-archive failure: material edit refused, X edits with undo cycles, export, import, edit X again. Usage: node ov-import-probe.mjs <outdir> [skipMaterial] */
import { chromium } from "playwright";
import { mkdirSync, statSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const out = process.argv[2]; const skipMaterial = process.argv[3] === "skip"; mkdirSync(`${out}/shots`, { recursive: true });
const a = APPS["3d"]; const browser = await chromium.launch(); const x = new Ctx(a, browser, { out, shots: `${out}/shots` }); await x.init();
await x.page.addInitScript(() => {
  const P = globalThis.__ow = { t0: performance.now(), rows: [] }; const W = Worker.prototype.postMessage;
  const wk = new WeakSet(); P.req = new Map(); P.slow = [];
  Worker.prototype.postMessage = function (m, ...a) { try {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; const t = d?.timings ?? {}; const guest = Number(t.guestLeftAtEpochMs) - Number(t.guestEnteredAtEpochMs) || 0; const r = P.req.get(d?.requestId); if (r && (guest > 80 || performance.now() - r.at > 400)) P.slow.push(`${Math.round(performance.timeOrigin + r.at)}->${Math.round(performance.timeOrigin + performance.now())} ${r.kind} ${r.actor} guest=${Math.round(guest)}ms total=${Math.round(performance.now() - r.at)}ms`); }); }
    if (m?.actorId) { P.rows.push(`${Math.round(performance.timeOrigin + performance.now())} ${m.kind} ${m.actorId}`); if (m.requestId) P.req.set(m.requestId, { at: performance.now(), kind: m.kind, actor: m.actorId }); }
  } catch {} return Reflect.apply(W, this, [m, ...a]); };
});
await x.boot(240000);
const note = s => console.log(s);
try {
  if (!skipMaterial) {
    const e = await x.editField(a.rows.material, "Young's Modulus", { keys: ["material.e"], value: 0, group: "Materials", refuse: true, max: 20000 }); note(`refused edit kept=${e.pass}`);
    await x.solved(120000);
    const r = await x.editField(a.rows.material, "Young's Modulus", { keys: ["material.e"], value: 210000000000, group: "Materials", stay: true }); note(`restore ${r.pass}`);
    await x.solved(250000);
  }
  for (let i = 0; i < 6; i++) { const e = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 5 + i * 0.25, group: "Nodes" }); if (i % 2) { await x.page.mouse.move(...a.wheel); await x.page.keyboard.press("Control+z"); } await x.solved(250000); note(`edit ${i} ${e.pass}`); }
  let dl; const wait = x.page.waitForEvent("download", { timeout: 60000 }); await x.runAction("exportDocument", {}); dl = await wait; const path = `${out}/export.semio-archive`; await dl.saveAs(path); note(`export ${statSync(path).size} bytes`);
  { const { writeFileSync } = await import("node:fs"); const jp = `${out}/probe.json`; writeFileSync(jp, JSON.stringify({ probe: true })); const pj = await x.importFile(jp); const al = await x.waitAlert(/./, 15000); note(`probe-json picked=${pj.ok} alert=${JSON.stringify(al)}`); await x.toSummary(); }
  await x.page.evaluate(() => { performance.clearMarks(); globalThis.__imp0 = performance.now(); }); const mark = x.mark(); const t0 = Date.now(); const picked = await x.importFile(path); const tSet = Date.now(); note(`picked ${picked.ok} (file set ${tSet - t0} ms after click)`); globalThis.tSet = tSet; await x.sleep?.(1000);
  const noticeMs = await x.until(async () => /Opened “[^”]*” as a new document|als neues Dokument geöffnet/.test(await x.page.evaluate(() => document.body.innerText)), 240000, 100); note(`notice after ${noticeMs} ms`);
  await x.until(async () => a.pending.test(await x.caption()), 5000, 100); await x.solved(200000); await x.toSummary(); await x.counts(); note(`ready to edit ${Date.now() - t0} ms after import`);
  const edit = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 6.25, group: "Nodes", max: 15000 }); const rel = str => str.replace(/(\d{13})/g, d => '+' + (Number(d) - globalThis.tSet) + 'ms'); note(`actors: ${rel(JSON.stringify((await x.page.evaluate(() => { const r = globalThis.__ow.rows; const seen = new Map(); for (const row of r) { const [t, kind, id] = row.split(' '); const k = kind + ' ' + id; if (!seen.has(k)) seen.set(k, [Number(t), Number(t), 0]); const v = seen.get(k); v[1] = Number(t); v[2] += 1; } return [...seen].map(([k, v]) => k + ' first ' + v[0] + ' last ' + v[1] + ' n=' + v[2]); }))))}`); note(`switch marks: ${(await x.page.evaluate(() => performance.getEntriesByType('mark').filter(m => m.name.startsWith('exp.switch.')).map(m => m.name.slice(11) + '@epoch' + Math.round(performance.timeOrigin + m.startTime)).join(' ')))}`); note(`edit after import: ${edit.observed}`);
  await x.page.waitForTimeout(12000); note(`FINAL switch marks: ${rel(await x.page.evaluate(() => performance.getEntriesByType('mark').filter(m => m.name.startsWith('exp.switch.')).map(m => m.name.slice(11) + '@epoch' + Math.round(performance.timeOrigin + m.startTime)).join(' ')))}`);
  note(`SLOW turns: ${rel(JSON.stringify(await x.page.evaluate(() => globalThis.__ow.slow.filter(r => Number(r.slice(0,13)) > 0))))}`);
  note(`import->edit done after ${Date.now() - t0} ms`); for (const l of x.logs.slice(mark)) if (!/g3d-probe turn-effects/.test(l.text)) note(`+${l.t - t0}ms ${l.type} ${l.text.slice(0, 300)}`);
} catch (e) { note("ERR " + e.stack.slice(0, 500)); } finally { await browser.close(); }
