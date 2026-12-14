/** 🏁 Headless end-to-end matrix runner. Each row carries interactiveMs (first-effect budget) and effectMs (measured); a correct check over budget is SLOW and counts as a failure. Usage: node run.mjs <2d|3d|viewer2d|viewer3d> [--only ids|areas|E3D-16,...] [--skip-slow] [--boot-timeout 420] [--list] [--headed] [--url URL] [--append] [--force]
 * --legacy-caption: smoke against a wasm without the DOM results caption (2D before the caption fix): boot and solved waits ignore the caption (fixed 15 s solve wait); caption-reading checks are then meaningless.
 * --force keeps running checks after a boot-hang (smoke of the shell selectors only; rows are marked forced).
 * --resume keeps the rows already in <out>/results.jsonl and runs only the checks without one (resumes a run a reboot or crash cut short); harness-error rows rerun. A crashed browser is relaunched and its check retried once. */
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { BootHang, Ctx } from "./lib.mjs";
import { budgetOf, judge } from "./budgets.mjs";
import { coreChecks } from "./checks-core.mjs";
import { modelChecks } from "./checks-model.mjs";
import { resultsChecks } from "./checks-results.mjs";
import { viewerChecks } from "./checks-viewer.mjs";
import { writeGuestTrace } from "./guest-trace.mjs";

const argv = process.argv.slice(2);
const flag = (n, dflt) => { const i = argv.indexOf(`--${n}`); return i < 0 ? dflt : argv[i + 1]?.startsWith("--") || argv[i + 1] === undefined ? true : argv[i + 1]; };
const appKey = { "2d": "2d", "3d": "3d", v2d: "viewer2d", v3d: "viewer3d", viewer2d: "viewer2d", viewer3d: "viewer3d" }[argv[0]];
if (!appKey) { console.error("usage: node run.mjs <2d|3d|viewer2d|viewer3d> [--only ids] [--skip-slow] [--boot-timeout s] [--list] [--headed] [--url u] [--append] [--force] [--legacy-caption] [--out dir]"); process.exit(2); }
const app = { ...APPS[appKey], url: flag("url", APPS[appKey].url) };
const here = fileURLToPath(new URL("../🗑️generated/matrix-v3/", import.meta.url));
const out = flag("out", false) ? String(flag("out")).replaceAll("\\", "/") : `${here}${appKey}`, dirs = { out, shots: `${out}/shots` };
const bootMs = Number(flag("boot-timeout", 420)) * 1000;
const only = String(flag("only", "")).split(",").map(s => s.trim()).filter(Boolean);
const RANK = { viewer: 0, shell: 0, selection: 1, utilities: 1, camera: 1, delete: 2, history: 2, inspection: 3, tree: 3, actions: 4, results: 5, playback: 5, "import-export": 6, clipboard: 6, roles: 7, language: 8, settings: 8, windows: 9, examples: 10 };

const all = app.kind === "viewer" ? viewerChecks(app) : [...coreChecks(app), ...modelChecks(app), ...resultsChecks(app)];
const dimKey = app.dim;
const invIds = c => (c.inv?.[dimKey] ?? []).map(i => typeof i === "number" ? `${app.inv}-${String(i).padStart(2, "0")}` : i);
let checks = all.map((c, i) => ({ ...c, order: i, invIds: invIds(c) })).sort((p, q) => (RANK[p.area] ?? 5) - (RANK[q.area] ?? 5) || p.order - q.order);
if (only.length) checks = checks.filter(c => only.some(t => c.id === t || c.id.startsWith(t.endsWith(".") ? t : `${t}.`) || c.id.startsWith(t) && t.endsWith(".") || c.area === t || c.invIds.includes(t.toUpperCase())));
if (flag("skip-slow", false)) checks = checks.filter(c => !c.slow);
if (checks.length === 0) {
  console.error(`No matrix checks selected for ${appKey}${only.length ? ` (${only.join(", ")})` : ""}`);
  process.exit(2);
}
if (flag("list", false)) { for (const c of checks) console.log(`${c.id}\t${c.area}\t${budgetOf(c)} ms\t${c.invIds.join(",")}\t${c.expected}`); console.log(`${checks.length} checks`); process.exit(0); }

const resume = flag("resume", false) === true;
if (!flag("append", false) && !resume) rmSync(out, { recursive: true, force: true });
mkdirSync(dirs.shots, { recursive: true });
const jsonl = `${out}/results.jsonl`;
if (resume && existsSync(jsonl)) {
  const done = new Set(readFileSync(jsonl, "utf8").split("\n").filter(Boolean).flatMap(l => { try { return [JSON.parse(l)]; } catch { return []; } }).filter(r => r.status !== "BOOT-HANG" && !String(r.observed).startsWith("harness error")).map(r => r.id));
  checks = checks.filter(c => !done.has(`${app.key}.${c.id}`));
  console.log(`--resume: ${done.size} rows kept, ${checks.length} checks left`);
  if (checks.length === 0) process.exit(0);
}
const emit = row => { appendFileSync(jsonl, JSON.stringify(row) + "\n"); tally[row.status] = (tally[row.status] ?? 0) + 1; console.log(`${row.status.padEnd(9)} ${row.id} (${row.ms} ms${row.effectMs != null ? `, effect ${row.effectMs}/${row.interactiveMs} ms${row.effectStep ? ` [${row.effectStep}]` : ""}` : ""}) ${String(row.observed).slice(0, 160)}`); };
const tally = {};
const withTimeout = (p, ms) => new Promise((resolve, reject) => { const t = setTimeout(() => reject(new Error(`timeout after ${Math.round(ms / 1000)} s`)), ms); p.then(v => { clearTimeout(t); resolve(v); }, e => { clearTimeout(t); reject(e); }); });

const launch = () => chromium.launch({ headless: !flag("headed", false) });
const crashed = e => /Target crashed|has been closed|Browser closed|Target closed/i.test(String(e));
let browser = await launch();
const stop = async () => { await browser.close().catch(() => {}); };
process.on("SIGINT", async () => { await stop(); process.exit(130); });
let code = 0;
try {
  const open = async () => { const c = new Ctx(app, browser, dirs); c.legacyCaption = flag("legacy-caption", false) === true; await c.init(); return c; };
  let x = await open();
  const relaunch = async () => { await browser.close().catch(() => {}); browser = await launch(); x = await open(); await x.boot(bootMs); };
  if (process.env.FEM_RETIRE_TRACE === "1") {
    x.page.on("console", message => {
      if (message.text().includes("[FEM2D-RETIRE")) appendFileSync(`${out}/fem2d-retirement-live.txt`, message.text() + "\n");
    });
  }
  const t0 = Date.now();
  try { const ms = await x.boot(bootMs); emit({ id: `${app.key}.boot`, app: app.key, area: "boot", action: `Open ${app.url}, wait for Demo`, expected: "Model window shows the Demo model (Nodes > 0, Results caption not Pending)", observed: `ready after ${ms} ms; calibration ${JSON.stringify(x.calibration ?? null)}`, pass: true, status: "PASS", ms, shot: await x.shot(`${app.key}.boot`), inv: [], console: x.consoleSince(0) }); }
  catch (e) {
    const shot = await x.shot(`${app.key}.boot-hang`); const tail = x.logs.slice(-8).map(l => `${l.type} ${l.text.slice(0, 160)}`);
    writeFileSync(`${out}/boot-hang-console.txt`, x.logs.map(l => `${l.type} ${l.text}`).join("\n"));
    emit({ id: `${app.key}.boot-hang`, app: app.key, area: "boot", action: `Open ${app.url}`, expected: "Model window shows the Demo model within the boot timeout", observed: e instanceof BootHang ? e.message : String(e), pass: false, status: "BOOT-HANG", ms: Date.now() - t0, shot, inv: [], console: { tail } });
    code = 3; if (!flag("force", false)) throw e;
    console.log("--force: continuing without a booted model (smoke of shell selectors only)");
  }
  let fresh = true; let firstRun = true; const forced = code === 3;
  const relaunched = new Set();
  for (let i = 0; i < checks.length; i++) {
    const c = checks[i];
    const row = { forced, id: `${app.key}.${c.id}`, app: app.key, area: c.area, action: c.action, expected: c.expected, inv: c.invIds };
    const t = Date.now(); let res;
    try {
      if ((c.fresh && !fresh && !forced) || x.needsReload) { await x.reload(bootMs); x.needsReload = false; x.exported = x.exported; }
      else if (!fresh && !forced && !(await x.healthy().catch(() => false))) await x.reload(bootMs);
      fresh = false; firstRun = false;
      const mark = x.mark(); x.freeLayout = false; x.resetEffects();
      try { res = await withTimeout(c.run(x), c.timeout ?? 120000); }
      catch (e) { res = { pass: false, observed: (process.env.MATRIX_STACK ? String(e.stack).split("\n").filter(l => /matrix-v3/.test(l)).slice(0, 4).map(l => l.replace(/^.*matrix-v3./, "")).join(" <- ") + " | " : "") + String(e.message ?? e).split("\n").map(l => l.trim()).filter((l, i) => i === 0 || /locator\(|intercepts|not visible|not enabled|not stable|outside of the viewport/.test(l)).slice(0, 5).join(" || ").slice(0, 700) }; if (/timeout after/.test(res.observed)) x.needsReload = true; }
      row.measured = x.effectMs(); row.effectStep = x.effectStep(); row.steps = x.effectSteps();
      if (c.after) await withTimeout(c.after(x), 60000).catch(() => {});
      const con = x.consoleSince(mark);
      if (res.pass === true && con.fatal > 0) { res.pass = false; res.observed += ` | CONSOLE FATAL: ${con.fatalFirst.join(" || ")}`; }
      if (res.pass === false) { const stall = con.stall ?? await x.stallBand(); if (stall) { res.observed += ` [STALL: ${stall.slice(0, 200)}]`; res.stall = true; } }
      if (con.stall || /native-return-refused|command-stalled/.test(String(res.observed))) x.needsReload = true;
      row.console = con;
    } catch (e) {
      if (e instanceof BootHang) { row.observed = `reload ${e.message}`; row.pass = false; row.status = "BOOT-HANG"; row.ms = Date.now() - t; row.shot = await x.shot(row.id); emit(row); code = 3; break; }
      res = { pass: false, observed: `harness error ${String(e).slice(0, 300)}` };
      if (crashed(e) && !relaunched.has(c.id)) { relaunched.add(c.id); console.log(`browser crashed at ${row.id}: relaunching and retrying it`); await relaunch(); fresh = true; i--; continue; }
    }
    const gateStep = (res.effectMs ?? row.measured) === row.measured ? row.effectStep : null;
    const verdict = judge(c, res, row.measured ?? null, gateStep);
    row.observed = verdict.slow ? `${res.observed} | SLOW: ${verdict.slow}` : res.observed; row.pass = res.pass === true && !verdict.slow ? true : res.pass === null ? null : false; row.status = verdict.status;
    Object.assign(row, { interactiveMs: verdict.interactiveMs, effectMs: verdict.effectMs, settleMs: verdict.settleMs, settleBudgetMs: verdict.settleBudgetMs, latency: verdict.unmeasured ? "unmeasured" : c.static ? "static" : "measured" });
    delete row.measured; row.effectStep = gateStep; if (!row.steps || row.steps.length < 2) delete row.steps;
    if (res.stall) row.stall = true;
    if ((row.status === "FAIL" || row.status === "SLOW") && code === 0) code = 1;
    row.ms = Date.now() - t; row.shot = await x.shot(row.id); emit(row);
  }
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(x.page, `${out}/guest-trace.json`);
  if (process.env.FEM_RETIRE_TRACE === "1") {
    const diagnostics = new Set(x.logs.filter(row => row.text.includes("[FEM2D-RETIRE")).map(row => row.text.replace(/^\[worker\] /, "")));
    writeFileSync(`${out}/fem2d-retirement.txt`, [...diagnostics].join("\n"));
  }
} catch (e) {
  if (!(e instanceof BootHang)) console.error(e);
  if (code === 0) code = 1;
}
finally { await stop(); }
console.log(`summary ${JSON.stringify(tally)} (SLOW counts as failure)`);
console.log(`done, results in ${jsonl}`);
process.exit(code);
