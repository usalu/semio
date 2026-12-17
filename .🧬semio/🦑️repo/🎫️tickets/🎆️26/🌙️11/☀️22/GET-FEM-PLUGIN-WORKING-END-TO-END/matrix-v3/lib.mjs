/** 🧰 Page helpers of the v3 matrix: boot gate, panels, tree selection, canvas gestures, field edits, palette actions, pixel probes. */
import { createHash } from "node:crypto";
import { mkdirSync } from "node:fs";
import { VIEWPORT } from "./apps.mjs";
import { activateGuestTrace } from "./guest-trace.mjs";
import { CAMERA_LONG_TASK_MS, CAMERA_P95_MS, CAMERA_STALL_MS } from "./budgets.mjs";
import { camLatency, installCamProbe, zoomEffect, zoomReturn } from "./cam-probe.mjs";
import { installEffectProbe } from "./effect-probe.mjs";

const SIDE = ["Results", "History", "Settings", "Command", "Display", "Marketplace", "Tasks", "Chat"];

export class BootHang extends Error {}
export const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
export const HOVER_MS = Number(process.env.MATRIX_HOVER_MS ?? 400);
export const FIRST_MOVE_GAP_MS = 24;
export const CAM_IDLE_MS = 160;
export { zoomEffect, zoomReturn };
export const STRUCTURE_RULE = { 2: "Math.abs(r-148)<14&&Math.abs(g-163)<14&&Math.abs(b-184)<14", 3: "r>95&&r<175&&g>105&&g<180&&b>90&&b<170&&g>=r-8&&Math.max(r,g,b)-Math.min(r,g,b)<45" };
export const esc = s => String(s).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
export const words = id => id.replace(/([A-Z])/g, " $1").replace(/^./, c => c.toUpperCase()).replace(/\bUdl\b/, "UDL").trim();
export const same = (a, b) => {
  const x = Number(a), y = Number(b);
  if (String(a).trim() !== "" && String(b).trim() !== "" && Number.isFinite(x) && Number.isFinite(y)) return Math.abs(x - y) <= 1e-6 * Math.max(1, Math.abs(y));
  return String(a).trim().toLowerCase() === String(b).trim().toLowerCase();
};

export class Ctx {
  constructor(app, browser, dirs) { this.app = app; this.browser = browser; this.dirs = dirs; this.logs = []; this.t0 = Date.now(); this.dialogs = []; this.effects = []; this.imgProbeMs = 0; mkdirSync(dirs.shots, { recursive: true }); }
  async init() {
    await this.context?.close().catch(() => {});
    this.context = await this.browser.newContext({ locale: "en-US", viewport: VIEWPORT, acceptDownloads: true });
    await this.context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(this.app.url).origin }).catch(() => {});
    await this.context.addInitScript(installCamProbe);
    await this.context.addInitScript(installEffectProbe);
    const page = this.page = await this.context.newPage();
    if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(page);
    page.on("console", m => this.logs.push({ t: Date.now(), type: m.type(), text: m.text().slice(0, 600) }));
    page.on("worker", w => w.on("console", m => this.logs.push({ t: Date.now(), type: m.type(), text: `[worker] ${m.text()}`.slice(0, 600) })));
    page.on("pageerror", e => this.logs.push({ t: Date.now(), type: "pageerror", text: String(e.message ?? e).slice(0, 600) }));
    page.on("dialog", d => { this.dialogs.push(d.message()); d.dismiss().catch(() => {}); });
  }
  mark() { return this.logs.length; }
  resetEffects() { this.effects = []; }
  lat(ms, step = null) { if (ms >= 0) this.effects.push({ ms, step }); return ms; }
  fx(ms, step = null) { if (ms >= 0) this.effects.push({ ms: Math.max(0, ms - this.imgProbeMs), step }); return ms; }
  effectMs() { return this.effects.length ? Math.max(...this.effects.map(e => e.ms)) : null; }
  effectStep() { const top = this.effects.reduce((m, e) => (m === null || e.ms > m.ms ? e : m), null); return top?.step ?? null; }
  effectSteps() { return this.effects.map(e => ({ ms: e.ms, step: e.step })); }
  async fxArm(spec, o = {}) { await this.page.evaluate(([s, o]) => window.__fx.arm(s, o), [spec, o]); this.fxT0 = Date.now(); }
  async fxAfter(verify, { wait = 10000 } = {}) {
    const probe = await this.fxWait(Math.min(wait, 10000)).catch(() => ({ fired: false, ms: -1 })), v = await verify();
    return { v, probe, harnessMs: Date.now() - this.fxT0 };
  }
  async fxWait(ms = 15000) { return this.page.evaluate(ms => window.__fx.wait(ms), ms); }
  async fxOff() { await this.page.evaluate(() => window.__fx?.disarm()).catch(() => {}); }
  async effect(spec, action, { from, wait = 15000, verify = null } = {}) {
    await this.fxArm(spec, { from });
    try {
      const out = await action();
      if (verify) { const { v, probe, harnessMs } = await this.fxAfter(verify, { wait }); return { ...probe, out, v, harnessMs }; }
      const t = this.fxT0, r = await this.fxWait(wait); return { ...r, out, v: 0, harnessMs: Date.now() - t };
    } finally { await this.fxOff(); }
  }
  record(r, step, harnessMs = -1) {
    if (r.fired) { this.lat(r.ms, step); return r.ms; }
    if (harnessMs >= 0) { const why = r.noSpec ? "harness clock, no probe spec" : "harness clock, probe did not fire"; this.lat(harnessMs, step ? `${step} (${why})` : why); return harnessMs; }
    return -1;
  }
  async timed(action, cond, { ms = 30000, step = 40, fx = null, from, label = null } = {}) {
    const t = Date.now();
    if (fx) {
      const r = await this.effect(fx, action, { from, wait: Math.min(ms, 15000), verify: () => this.until(cond, ms, step) });
      return r.v < 0 ? -1 : this.record(r, label, r.harnessMs);
    }
    await action();
    const r = await this.until(cond, ms, step), e = r < 0 ? -1 : Date.now() - t;
    return this.lat(e, label);
  }
  consoleSince(mark) {
    const rows = this.logs.slice(mark);
    const noise = /\[DEBUG\]|React DevTools|\[vite\]|follow unit|semio dev ·/;
    const closeProbe = /^(?:\[worker\] )?\[PROBE native\.begin_close stage=\w+ unsupported backtrace\]$/;
    const errors = rows.filter(r => r.type === "pageerror" || (/error/.test(r.type) && !noise.test(r.text) && !closeProbe.test(r.text)));
    const fatal = errors.filter(r => /panic|wasm trap|unreachable|RuntimeError|pageerror|stale|native-return-refused|cleanup faulted|Unsupported/i.test(r.text) || r.type === "pageerror");
    const stalled = rows.find(r => /command stalled|command-stalled/.test(r.text));
    return { errors: errors.length, fatal: fatal.length, noise: rows.length - errors.length, first: errors.slice(0, 4).map(r => r.text.slice(0, 220)), fatalFirst: fatal.slice(0, 3).map(r => r.text.slice(0, 220)), stall: stalled?.text.slice(0, 200) };
  }
  async stallBand() { const band = this.page.getByText(/has not answered ["“”„].*["“”] for \d+ s/).first(); return (await this.visible(band)) ? band.textContent().catch(() => undefined) : undefined; }
  async text() { return this.page.locator("body").innerText().catch(() => ""); }
  async aria() { return this.page.locator("body").ariaSnapshot().catch(() => ""); }
  async until(fn, ms = 30000, step = 100) {
    const t = Date.now();
    while (Date.now() - t < ms) { try { const r = await fn(); if (r) return Date.now() - t; } catch {} await sleep(step); }
    return -1;
  }
  btn(name, exact = true, scope = this.page) { return scope.getByRole("button", { name, exact }); }
  async isOn(loc) { try { return await loc.isChecked(); } catch { return (await loc.getAttribute("aria-checked")) === "true"; } }
  async tap(loc, timeout = 2500) { try { await loc.click({ timeout }); } catch { await loc.dispatchEvent("click"); } }
  async press(loc, timeout = 8000) { await loc.evaluate(e => e.scrollIntoView({ block: "center", inline: "nearest" })).catch(() => {}); try { await loc.click({ timeout }); } catch { await loc.dispatchEvent("click"); } }
  async visible(loc) { return (await loc.count().catch(() => 0)) > 0 && await loc.first().isVisible().catch(() => false); }

  async bootState() {
    const t = await this.text();
    const loading = /Loading plugins/.test(t);
    if (this.app.kind === "viewer") {
      const view = await this.page.locator(`[aria-label="${this.app.viewLabel}"]`).count();
      return { ready: !loading && view > 0, loading, detail: `loading=${loading} view=${view} len=${t.length}` };
    }
    const nodes = Number((/Nodes \((\d+)\)/.exec(t) ?? /Nodes\s+(\d+)/.exec(t) ?? [])[1] ?? (/\S · .*\bNode\b/.test(t) ? 1 : 0));
    const caption = await this.caption();
    const solved = this.legacyCaption || (this.app.bootCaption.test(caption) && !this.app.pending.test(caption));
    const view = await this.page.locator(`[aria-label="${this.app.viewLabel}"]`).count();
    return { ready: nodes > 0 && solved && view > 0, loading, detail: `loading=${loading} modelView=${view} nodes=${nodes} caption=${JSON.stringify(caption)} len=${t.length}` };
  }

  async calibrate() {
    await this.canvasLayout(); await this.stable(this.app.modelClip, 8000, 150);
    this.imgProbeMs = await this.probeCost();
    const clip = { ...this.app.modelClip, y: 100, height: 660 }, png = (await this.screenshotBytes(clip)).toString("base64"), dim = this.app.dim;
    const f = await this.page.evaluate(async ({ png, dim }) => {
      const bmp = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
      const cv = new OffscreenCanvas(bmp.width, bmp.height), cx = cv.getContext("2d"); cx.drawImage(bmp, 0, 0);
      const { data, width, height } = cx.getImageData(0, 0, bmp.width, bmp.height);
      const px = (x, y) => { const i = (y * width + x) * 4; return [data[i], data[i + 1], data[i + 2]]; };
      const line = dim === 2 ? ([r, g, b]) => Math.abs(r - 148) < 14 && Math.abs(g - 163) < 14 && Math.abs(b - 184) < 14 : ([r, g, b]) => r > 95 && r < 175 && g > 105 && g < 180 && b > 90 && b < 170 && g >= r - 8 && Math.max(r, g, b) - Math.min(r, g, b) < 45;
      const blue = ([r, g, b]) => b > 195 && r < 150 && g > 140 && g < 215;
      const mask = (fn) => { const m = new Uint8Array(width * height); for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) if (fn(px(x, y))) m[y * width + x] = 1; return m; };
      const L = mask(line); let minx = width, maxx = 0, miny = height, maxy = 0, cnt = 0;
      for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) if (L[y * width + x]) { cnt++; if (x < minx) minx = x; if (x > maxx) maxx = x; if (y < miny) miny = y; if (y > maxy) maxy = y; }
      const out = { bbox: [minx, miny, maxx, maxy], lineCount: cnt };
      if (dim === 3) {
        const runs = [];
        for (let x = 2; x < width - 2; x++) { let best = 0, bs = 0, run = 0, gap = 0, st = 0; for (let y = 0; y < height; y++) { const on = L[y * width + x] || L[y * width + x - 1] || L[y * width + x + 1]; if (on) { if (!run) st = y; run++; gap = 0; if (run > best) { best = run; bs = st; } } else if (run && ++gap <= 2) { run++; } else { run = 0; gap = 0; } } if (best >= 50) runs.push({ x, len: best, y: bs + best / 2 }); }
        runs.sort((a, b) => b.len - a.len); const picked = []; for (const r of runs) if (picked.every(p => Math.abs(p.x - r.x) > 45)) picked.push(r);
        out.points = picked.slice(0, 3).map(r => [r.x, Math.round(r.y)]);
      } else {
        const B = mask(blue), seen = new Uint8Array(width * height), comps = [];
        for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) if (B[y * width + x] && !seen[y * width + x]) { const q = [[x, y]]; seen[y * width + x] = 1; let sx = 0, sy = 0, n = 0; while (q.length) { const [cx2, cy2] = q.pop(); sx += cx2; sy += cy2; n++; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]]) { const nx = cx2 + dx, ny = cy2 + dy; if (nx >= 0 && ny >= 0 && nx < width && ny < height && B[ny * width + nx] && !seen[ny * width + nx]) { seen[ny * width + nx] = 1; q.push([nx, ny]); } } } if (n >= 3) comps.push({ x: sx / n, y: sy / n, n }); }
        const merged = []; for (const c of comps) { const m = merged.find(o => Math.hypot(o.x - c.x, o.y - c.y) < 9); if (m) { m.x = (m.x * m.n + c.x * c.n) / (m.n + c.n); m.y = (m.y * m.n + c.y * c.n) / (m.n + c.n); m.n += c.n; } else merged.push({ ...c }); }
        comps.length = 0; comps.push(...merged.filter(c => c.n >= 20));
        comps.sort((a, b) => a.y - b.y); out.comps = comps.length;
        if (comps.length >= 2) { const y1 = comps[1].y; const row = comps.filter(c => Math.abs(c.y - y1) < 12).sort((a, b) => a.x - b.x); out.points = [[comps[0].x, comps[0].y], [row[0].x, row[0].y], [row[row.length - 1].x, row[row.length - 1].y]].map(p => p.map(Math.round)); } else out.points = [];
      }
      return out;
    }, { png, dim });
    const a = this.app, P = (p, k) => [clip.x + p[0], clip.y + p[1]];
    if (!f.points?.length) { this.calibration = { ok: false, ...f }; return this.calibration; }
    const pts = f.points.map(P); const A = pts[0], B = pts[1] ?? pts[0], C = pts[2] ?? pts[1] ?? pts[0];
    a.nodeA = { re: null, at: A.map(Math.round) }; a.nodeB = { re: null, at: B.map(Math.round) }; a.nodeC = { re: null, at: C.map(Math.round) };
    const [x0, y0, x1, y1] = f.bbox; const bx0 = clip.x + x0 - 8, by0 = clip.y + y0 - 8, bx1 = clip.x + x1 + 8, by1 = clip.y + y1 + 8;
    a.marquee = [Math.max(bx0, clip.x + 5), Math.max(by0, clip.y + 40), Math.min(bx1, clip.x + clip.width - 5), Math.min(by1, clip.y + clip.height - 20)];
    const [m0, m1, m2, m3] = a.marquee; a.lasso = [[m0, m1], [m2, m1], [m2, m3], [m0, m3], [m0, m1]];
    a.empty = [clip.x + 300, clip.y + (a.dim === 3 ? 120 : 110)]; a.wheel = a.nodeA.at;
    this.calibration = { ok: true, A: a.nodeA.at, B: a.nodeB.at, C: a.nodeC.at, marquee: a.marquee, bbox: f.bbox, lineCount: f.lineCount };
    return this.calibration;
  }
  async probeCost(n = 3) { const t = Date.now(); for (let i = 0; i < n; i++) await this.hash(); return Math.round((Date.now() - t) / n); }
  async healthy() {
    const t = await this.text();
    if (/Loading plugins/.test(t) || await this.stallBand()) return false;
    return (await this.page.locator(`[aria-label="${this.app.viewLabel}"]`).count()) > 0;
  }
  async boot(maxMs = 180000, url = this.app.url) {
    const t = Date.now(); let last = { detail: "no state" };
    await this.page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }).catch(e => { last = { detail: `goto failed ${e.message.slice(0, 120)}` }; });
    while (Date.now() - t < maxMs) {
      await this.page.waitForTimeout(1500);
      if (this.app.kind === "editor") await this.openWorkbench().catch(() => {});
      last = await this.bootState().catch(e => ({ ready: false, detail: String(e).slice(0, 100) }));
      if (last.ready) { await this.stable(this.app.modelClip, 8000, 200); if (this.app.kind === "editor") await this.calibrate().catch(e => { this.calibration = { ok: false, err: String(e).slice(0, 120) }; }); return Date.now() - t; }
    }
    const err = new BootHang(`boot-hang after ${Math.round((Date.now() - t) / 1000)} s: ${last.detail}`);
    err.detail = last.detail; throw err;
  }
  async reload(maxMs = 180000) {
    await this.init(); this.treeHasMember = undefined;
    return this.boot(maxMs);
  }

  async isPressed(name) {
    const b = this.btn(name).first();
    if (!(await b.count())) return null;
    const v = await b.getAttribute("aria-pressed"); const e = await b.getAttribute("aria-expanded");
    return v === "true" || (v === null && e === "true");
  }
  async settled(name, want, ms = 8000) { return this.until(async () => (await this.isPressed(name)) === want, ms, 40); }
  async panel(name, want = true) {
    if (want && SIDE.includes(name)) for (const o of SIDE) if (o !== name && (await this.isPressed(o)) === true) { await this.btn(o).first().click({ timeout: 8000 }); await this.settled(o, false); }
    const st = await this.isPressed(name);
    if (st === null) return false;
    if (st !== want) {
      const t = Date.now(); await this.btn(name).first().click({ timeout: 8000 }); await this.settled(name, want);
      if (want && name === "Artifact") await this.until(async () => (await this.artTree().count()) > 0, 4000, 40);
      this.panelMs = Date.now() - t;
    }
    return true;
  }
  async openWorkbench() {
    for (const o of SIDE) if ((await this.isPressed(o)) === true) { await this.btn(o).first().click({ timeout: 8000 }); await this.settled(o, false); }
    await this.panel("Artifact", true); await this.panel("Inspection", true);
  }
  artTree() { return this.page.getByRole("tree").first(); }
  inspTree() { return this.page.locator('[id="framework.panelTab.framework.panel.inspection"]').getByRole("tree").last(); }
  async sideOpen() { for (const o of SIDE) if ((await this.isPressed(o)) === true) return true; return false; }
  async ensureInsp() { if (this.app.kind === "editor" && ((await this.sideOpen()) || (await this.isPressed("Inspection")) !== true)) await this.inspOnly(); }
  async inspOnly() { for (const o of SIDE) if ((await this.isPressed(o)) === true) { await this.btn(o).first().click({ timeout: 8000 }); await this.settled(o, false); } await this.panel("Inspection", true); }
  async optionsLayout() {
    await this.ensureInsp();
    if ((await this.isPressed("Artifact")) === true) { await this.btn("Artifact").first().click({ timeout: 8000 }); await this.settled("Artifact", false); await this.layoutSettled(); }
    this.freeLayout = true;
  }
  async canvasLayout() {
    if (this.app.kind !== "editor" || this.freeLayout) return;
    await this.ensureInsp();
    if ((await this.isPressed("Artifact")) !== true) { await this.btn("Artifact").first().click({ timeout: 8000 }); await this.settled("Artifact", true); await this.layoutSettled(); }
    if (await this.paletteOpen().catch(() => false)) { await this.tap(this.modelPanel().getByRole("button", { name: /^Actions/ }).first()); await this.until(async () => !(await this.paletteOpen()), 3000, 40); await this.layoutSettled(); }
  }
  async layoutSettled(ms = 4000) {
    const box = async () => JSON.stringify(await this.page.locator(`[aria-label="${this.app.viewLabel}"]`).first().boundingBox().catch(() => null));
    let last = await box(), same2 = 0; const t = Date.now();
    while (Date.now() - t < ms && same2 < 2) { await sleep(80); const b = await box(); same2 = b === last ? same2 + 1 : 0; last = b; }
  }
  async viewCenter() {
    const b = await this.page.locator(`[aria-label="${this.app.viewLabel}"]`).first().boundingBox().catch(() => null);
    const c = this.app.modelClip, w = b?.width ?? c.width, h = b?.height ?? c.height, x0 = b?.x ?? c.x, y0 = b?.y ?? c.y;
    return { cx: x0 + w / 2, cy: y0 + h / 2, width: w, height: h };
  }
  async insp() { await this.ensureInsp(); return (await this.inspTree().innerText({ timeout: 4000 }).catch(() => "")).replace(/\n+/g, " | "); }
  async selIds() {
    const t = await this.insp(); const head = t.split(/\|\s*(?:NODE|ELEMENT|SOLID|SUPPORT|LOAD|REGION|COMBINATION|MATERIAL|SECTION)\s*\|/)[0];
    const many = /\d+\s+selected/i.test(t);
    if (!many) { const m = /\bID\s+(?:\|\s*)?(\S+)/.exec(t); return m ? [m[1]] : []; }
    return [...head.matchAll(/\|\s*(?:Node|Element|Solid|Support|Load Case|Load|Combination|Material|Section|Region):?\s+([A-Za-z0-9_.\-]+)/g)].map(m => m[1]);
  }
  async selection() {
    const t = await this.insp();
    const many = /(\d+)\s+selected/i.exec(t), id = /\bID\s+(?:\|\s*)?(\S+)/.exec(t);
    const summary = /Schema/i.test(t) && !many && !id;
    return { summary, n: many ? Number(many[1]) : id ? 1 : summary ? 0 : t.trim() ? 1 : 0, id: id?.[1] ?? null, text: t.slice(0, 140) };
  }
  async summaryCounts() {
    const t = await this.insp(); const o = {};
    for (const m of t.matchAll(/(Nodes|Elements|Solids|Regions|Supports|Load Cases|Combinations|Materials|Sections)\s+(?:\|\s*)?(\d+)/g)) o[m[1]] = Number(m[2]);
    return o;
  }
  async toSummary() {
    await this.ensureInsp();
    if ((await this.selection()).summary) return true;
    const [x, y] = this.app.empty; await this.hoverClick(x, y, { hover: 150 });
    return (await this.until(async () => (await this.selection()).summary, 30000)) >= 0;
  }
  async counts() {
    if (!(await this.toSummary())) return null;
    let k = {}; await this.until(async () => { k = await this.summaryCounts(); return Object.keys(k).length >= 3; }, 20000, 500);
    return Object.keys(k).length ? k : null;
  }
  async nodePositions() {
    return this.page.evaluate(() => { const o = {}; for (const e of document.querySelectorAll("[role=treeitem],[role=button]")) { const m = /^(\S+)\s·\s[(\[]([^)\]]+)[)\]]\s*Node/.exec((e.innerText ?? "").replace(/−/g, "-").replace(/\s+/g, " ").trim()); if (m) o[m[1]] = m[2].split(",").map(Number); } return o; });
  }
  async treeHeadCounts() {
    return this.page.evaluate(() => { const o = {}; for (const e of document.querySelectorAll("[role=tree] *")) { const m = /^([A-Za-z ]+?)\s*[(\[](\d+)[)\]]$/.exec((e.textContent ?? "").trim()); if (m) o[m[1].trim().toUpperCase()] = Number(m[2]); } return o; });
  }
  async pickPair(A, B) {
    await this.toSummary(); const r = await this.pickAt(A, { re: null }); await this.hoverClick(...B.at, { mod: "Shift" });
    const ms = await this.until(async () => (await this.selIds()).length >= 2, 12000, 300);
    return { ok: r.ok && ms >= 0, ids: await this.selIds() };
  }
  async workbench() { await this.openWorkbench(); }

  async scrollTree(d) { const t = this.artTree(); const b = await t.boundingBox().catch(() => null); await this.page.mouse.move(b ? b.x + 60 : 150, b ? b.y + Math.min(b.height / 2, 400) : 500); await this.page.mouse.wheel(0, d); await this.treeSettled(); }
  async treeSettled(ms = 900) {
    const snap = async () => (await this.artTree().innerText({ timeout: 1500 }).catch(() => "")).length;
    let last = await snap(), quiet = 0; const t = Date.now();
    while (Date.now() - t < ms && quiet < 2) { await sleep(60); const n = await snap(); quiet = n === last ? quiet + 1 : 0; last = n; }
  }
  rowLoc(re) { const t = this.artTree(); return t.getByRole("button", { name: re }).or(t.getByRole("treeitem", { name: re })); }
  async findRow(re) {
    let loc = this.rowLoc(re);
    if (await loc.count()) return loc.first();
    for (const d of [-9000, ...Array(40).fill(600)]) { await this.scrollTree(d); loc = this.rowLoc(re); if (await loc.count()) return loc.first(); }
    return null;
  }
  async expandGroup(name, { fx = null } = {}) {
    this.expandClicked = false;
    const hdr = this.artTree().getByRole("button", { name: new RegExp(`^${esc(name)}( \\(\\d+\\))?$`) }).first();
    if (!(await hdr.count())) { await this.findRow(new RegExp(`^${esc(name)}( \\(\\d+\\))?$`)); }
    if (!(await hdr.count())) return false;
    if ((await hdr.getAttribute("aria-expanded")) === "true") return true;
    const open = async () => (await hdr.getAttribute("aria-expanded")) === "true";
    this.expandClicked = true; await hdr.scrollIntoViewIfNeeded().catch(() => {}); if (fx) await this.fxArm(fx); await hdr.click({ timeout: 5000 }); await this.until(open, 2000, 40);
    if (!(await open())) { const b = await hdr.boundingBox(); if (b) { await this.page.mouse.click(9, b.y + b.height / 2); await this.until(open, 2000, 40); } }
    return (await hdr.getAttribute("aria-expanded")) === "true";
  }
  async openCases() {
    const cases = this.artTree().getByRole("treeitem", { name: / Load Case$/ }); let n = 0;
    for (let i = 0, c = await cases.count(); i < c; i++) { const it = cases.nth(i); if ((await it.getAttribute("aria-expanded")) === "false") { await it.click({ timeout: 6000 }); await this.until(async () => (await it.getAttribute("aria-expanded")) === "true", 2000, 40); n++; } }
    return n > 0;
  }
  async selectRow(re, { group, lat = false } = {}) {
    await this.workbench();
    if (group) await this.expandGroup(group);
    let row = await this.findRow(re);
    if (!row && group === "Load Cases" && (await this.openCases())) row = await this.findRow(re);
    if (!row) return { ok: false, why: `no tree row ${re}` };
    const before = await this.selection();
    const rowId = await row.getAttribute("id");
    const scoped = rowId?.includes("scope:") === true;
    const alreadySelected = (await row.getAttribute("aria-selected")) === "true";
    const accepts = async () => {
      const selection = await this.selection();
      if (selection.summary || selection.n !== 1) return false;
      if (scoped && (await row.getAttribute("aria-selected")) !== "true") return false;
      if (scoped && selection.id !== null) return rowId.endsWith(Buffer.byteLength(selection.id, "utf8") + ":" + selection.id);
      return alreadySelected || selection.id !== before.id || selection.text !== before.text;
    };
    if (alreadySelected && await accepts()) return { ok: true, ms: 0, sel: before };
    let verified = -1, probe = { fired: false, ms: -1 }, harnessMs = -1;
    for (let attempt = 0; attempt < 3 && verified < 0; attempt++) {
      await row.scrollIntoViewIfNeeded({ timeout: 8000 });
      await this.fxArm({ sel: { op: "picked" } }); const tc = Date.now();
      try { await row.click({ timeout: 8000 }); const r = await this.fxAfter(() => this.until(accepts, 15000, 40), { wait: 15000 }); probe = r.probe; verified = r.v; harnessMs = r.harnessMs; } finally { await this.fxOff(); }
    }
    const ms = verified < 0 ? -1 : probe.fired ? probe.ms : harnessMs;
    await this.until(async () => (await this.inspTree().locator("input,button,[role=combobox],[role=switch],[role=slider]").count()) > 0, 3000, 40);
    if (lat && verified >= 0) this.record(probe, "tree row select", harnessMs);
    return { ok: verified >= 0, ms, harnessMs, sel: await this.selection() };
  }
  async entityIds(group) {
    await this.panel("Artifact", true); await this.expandGroup(group);
    await this.artTree().getByRole("button", { name: new RegExp(`^${esc(group)}( \\(\\d+\\))?$`) }).first().evaluate(e => e.scrollIntoView({ block: "start" })).catch(() => {}); await this.treeSettled();
    const lines = (await this.artTree().innerText().catch(() => "")).split("\n").map(l => l.trim());
    const i = lines.findIndex(l => new RegExp(`^${esc(group.toUpperCase())} \\(\\d+\\)$`).test(l));
    const out = [];
    if (i >= 0) for (const l of lines.slice(i + 1)) { if (/^[A-Z][A-Z ]+( \(\d+\))?$/.test(l)) break; const m = /^(\S+) ·/.exec(l); if (m) out.push(m[1]); }
    return out;
  }
  async refId(group, n = 0) {
    const ids = await this.entityIds(group); if (ids[n]) return ids[n];
    const re = { Materials: / Material$/, Sections: / Section$/, "Load Cases": / Load Case$/ }[group]; if (!re) return undefined;
    await this.expandGroup(group);
    if (!(await this.rowLoc(re).count())) await this.findRow(re);
    const keyed = [...new Set(await this.rowLoc(re).evaluateAll(es => es.map(e => e.id.split(":").pop()).filter(Boolean)))]; if (keyed[n]) return keyed[n];
    const texts = [...new Set((await this.rowLoc(re).allInnerTexts()).map(t => t.split("\n")[0].trim()).filter(Boolean))];
    if (!texts[n]) return undefined;
    const row = this.rowLoc(re).filter({ hasText: texts[n] }).first();
    await this.press(row); const head = { Materials: /MATERIAL/, Sections: /SECTION/, "Load Cases": /LOAD CASE/ }[group]; await this.until(async () => head.test(await this.insp()), 30000, 100);
    return (await this.selection()).id ?? undefined;
  }
  async caseIds() {
    await this.panel("Artifact", true); await this.expandGroup("Combinations");
    const t = await this.artTree().innerText().catch(() => "");
    return [...new Set([...t.matchAll(/^\s*[\d.]+ ([A-Za-z][\w-]*) Term$/gm)].map(m => m[1]))];
  }
  historyPanel() { return this.page.locator('[id="framework.panelTab.framework.panel.history"]'); }
  async groupCount(name) {
    if ((await this.isPressed("Artifact")) !== true) await this.panel("Artifact", true);
    const find = () => this.page.evaluate(n => { const b = [...document.querySelectorAll("[role=tree] button,[role=tree] [role=button]")].map(e => e.textContent.trim()).find(t => new RegExp(`^${n} \\((\\d+)\\)$`).test(t)); return b ? Number(/\((\d+)\)/.exec(b)[1]) : null; }, name);
    let r = await find(); if (r !== null) return r;
    for (const d of [-9000, 3000, 3000, 3000]) { await this.scrollTree(d); r = await find(); if (r !== null) return r; }
    return null;
  }

  async caption() {
    const t = await this.text();
    return (/^[\t ]*(?:Updating results|Case: |Mode \d+|Buckling mode|Converged|Pending|Solving|Diverged|Analysis failed|Preparing)[^\n]*/m.exec(t)?.[0] ?? "").trim();
  }
  async solved(max = 150000, { fresh = 0, from } = {}) {
    if (this.legacyCaption) { await sleep(15000); return 15000; }
    if (fresh > 0) {
      const t = Date.now();
      if ((await this.until(async () => this.app.pending.test(await this.caption()) || (from !== undefined && (await this.hash(this.app.resultsClip)) !== from), fresh, 100)) < 0) return -1;
      const rest = await this.solved(Math.max(1000, max - (Date.now() - t)));
      return rest < 0 ? -1 : Date.now() - t;
    }
    return this.until(async () => {
      const caption = await this.caption();
      const eigenmode = /^(?:Mode \d+: -?\d+(?:\.\d+)? Hz\b|Buckling mode \d+: (?:Factor )?-?\d+(?:\.\d+)?\b)/.test(caption);
      return !this.app.pending.test(caption) && (this.app.bootCaption.test(caption) || eigenmode);
    }, max, 600);
  }
  async idle(max = 150000) { const ms = await this.solved(max); return ms >= 0; }

  async hover(x, y, ms = 1500) {
    await this.canvasLayout(); await this.page.mouse.move(x, y);
    const floor = Math.min(ms, HOVER_MS); await this.page.waitForTimeout(floor);
    if (ms > floor) await this.stable(this.app.modelClip, ms - floor, 100);
  }
  async hoverClick(x, y, { mod, button = "left", hover = 1500, fx = null, from } = {}) {
    await this.hover(x, y, hover);
    for (const m of [mod].flat().filter(Boolean)) await this.page.keyboard.down(m);
    if (fx) await this.fxArm(fx, { from });
    const t = Date.now(); await this.page.mouse.down({ button }); await this.page.mouse.up({ button });
    for (const m of [mod].flat().filter(Boolean).reverse()) await this.page.keyboard.up(m);
    return t;
  }
  async camArm() { await this.page.evaluate(() => window.__cam.arm()); }
  async camRead(ms = 2500) {
    let cam = null; const found = await this.until(async () => { cam = camLatency(await this.page.evaluate(() => window.__cam.read())); return cam; }, ms, 8);
    return found < 0 ? null : cam;
  }
  async camWatch(on) { await this.page.evaluate(on => window.__cam.watch(on), on); }
  async camStats() { return this.page.evaluate(() => window.__cam.stats()); }
  async wheelZoom(dy, clip = this.app.modelClip) {
    const h0 = await this.hash(clip); await this.page.waitForTimeout(CAM_IDLE_MS); await this.camArm(); await this.page.mouse.wheel(0, dy);
    const cam = await this.camRead(), changed = await this.changed(h0, null, 8000, clip);
    return { cam, changed: changed >= 0, ms: changed < 0 ? -1 : cam ? Math.round(cam.submitMs) : changed };
  }
  async drag(a, b, c, d, { n = 8, dt = 150, button = "left", mod, hover = 800, fx = null, fxUp = null } = {}) {
    await this.hover(a, b, hover);
    const clip = fx && fx !== true ? fx : this.app.modelClip, base = fx ? await this.hash(clip) : null; this.dragFx = -1; this.dragCam = null; this.dragSmooth = null;
    for (const m of [mod].flat().filter(Boolean)) await this.page.keyboard.down(m);
    await this.page.mouse.down({ button }); await this.page.waitForTimeout(fx ? FIRST_MOVE_GAP_MS : 100);
    if (fx) await this.camWatch(true);
    for (let i = 1; i <= n; i++) {
      const t = Date.now();
      if (fx && i === 1) await this.camArm();
      await this.page.mouse.move(a + (c - a) * i / n, b + (d - b) * i / n);
      if (fx && i === 1) {
        const cam = await this.camRead(), ms = await this.changed(base, null, 4000, clip);
        this.dragCam = cam; this.dragFx = ms < 0 ? -1 : cam ? Math.round(cam.submitMs) : Date.now() - t;
        if (cam && ms >= 0) this.lat(this.dragFx); else this.fx(this.dragFx);
      }
      else await this.page.waitForTimeout(dt);
    }
    if (fx) { this.dragSmooth = await this.camStats(); await this.camWatch(false); }
    await this.stable(clip, 2500, 120); if (fxUp) await this.fxArm(fxUp); await this.page.mouse.up({ button }); this.dragUp = Date.now();
    for (const m of [mod].flat().filter(Boolean).reverse()) await this.page.keyboard.up(m);
    return this.dragFx;
  }
  async rawDrag(a, b, c, d, { n = 10, dt = 100, fxUp = null } = {}) {
    const m = this.page.mouse; await m.move(a, b); await this.page.waitForTimeout(HOVER_MS); await m.down(); await this.page.waitForTimeout(100);
    for (let i = 1; i <= n; i++) { await m.move(a + (c - a) * i / n, b + (d - b) * i / n); await this.page.waitForTimeout(dt); }
    await this.stable(this.app.modelClip, 2500, 120); if (fxUp) await this.fxArm(fxUp); await m.up();
  }
  async lasso(pts, { fxUp = null } = {}) {
    await this.hover(pts[0][0], pts[0][1], 800); await this.page.mouse.down(); await this.page.waitForTimeout(100);
    for (const p of pts.slice(1)) { await this.page.mouse.move(p[0], p[1], { steps: 3 }); await this.page.waitForTimeout(80); }
    await this.stable(this.app.modelClip, 2500, 120); if (fxUp) await this.fxArm(fxUp); await this.page.mouse.up(); this.dragUp = Date.now();
  }
  async pickAt(spec, { mod, re = spec.re, differs = false, lat = false } = {}) {
    const [x, y] = spec.at; const was = differs ? (await this.selIds()).join(",") : null;
    for (const [dx, dy] of [[0, 0], [3, 0], [-3, 0], [0, 3], [6, 6]]) {
      const tc = await this.hoverClick(x + dx, y + dy, { mod, fx: { sel: { op: "picked" } } });
      const ok = async () => { const ids = await this.selIds(); const s = await this.selection(); return !s.summary && (!re || (s.id ? re.test(s.id) : true)) && s.n >= 1 && ids.length >= 1 && (was === null || ids.join(",") !== was); };
      const { v: ms, probe, harnessMs } = await this.fxAfter(() => this.until(ok, 16000, 40), { wait: 16000 });
      if (ms >= 0) { const e = probe.fired ? probe.ms : harnessMs; if (lat) this.record(probe, "pick", harnessMs); return { ok: true, ms, effectMs: e, harnessMs, downToShownMs: probe.fired ? probe.downMs : null, at: [x + dx, y + dy] }; }
    }
    return { ok: false, at: [x, y] };
  }
  async util(name) {
    const b = this.btn(name).first();
    if (!(await b.isVisible().catch(() => false))) { await this.tap(this.btn(/^Utilities/, false).first()); await this.until(async () => b.isVisible().catch(() => false), 3000, 40); }
    if ((await b.getAttribute("aria-pressed").catch(() => null)) === "true") return 0;
    const r = await this.effect({ pressed: { sel: await this.tag(b) } }, () => this.tap(b), { wait: 6000, verify: () => this.until(async () => (await b.getAttribute("aria-pressed")) === "true", 6000, 40) });
    const e = r.v < 0 ? -1 : r.fired ? r.ms : r.harnessMs; await this.stable(this.app.modelClip, 4000, 150); return e;
  }
  async utilsOpen() {
    if (!(await this.btn("Marquee Select").first().isVisible().catch(() => false)) && !(await this.btn("Transform").first().isVisible().catch(() => false))) { await this.tap(this.btn(/^Utilities/, false).first()); await this.until(async () => this.btn("Marquee Select").first().isVisible().catch(() => false), 3000, 40); }
  }
  async pressedTools() { return ((await this.aria()).match(/button "[A-Za-z ]+" \[pressed\]/g) ?? []).map(s => /"(.*)"/.exec(s)[1]); }
  async radio(name) { await this.utilsOpen(); const r = this.page.getByRole("radio", { name, exact: true }).first(); const p = await this.effect({ checked: { sel: await this.tag(r), value: true } }, () => this.tap(r), { wait: 4000, verify: () => this.until(async () => this.isOn(r), 4000, 40) }); return p.v < 0 ? -1 : p.fired ? p.ms : p.harnessMs; }
  async radioChecked() { return this.page.evaluate(() => [...document.querySelectorAll("[role=radio]")].filter(r => r.getAttribute("aria-checked") === "true" || r.checked).map(r => r.getAttribute("aria-label") ?? r.textContent.trim())); }

  modelPanel() { return this.page.getByRole("tabpanel", { name: "Model" }); }
  resultsPanel() { return this.page.getByRole("tabpanel", { name: "Results" }); }
  tabs() { return this.page.evaluate(() => [...document.querySelectorAll("[role=tab]")].map(e => e.textContent.trim() + "@" + Math.round(e.getBoundingClientRect().x))); }
  winButtons(win) { return this.page.getByRole("tablist").filter({ has: this.page.getByRole("tab", { name: win }) }).first(); }

  async screenshotBytes(clip) { return this.page.screenshot(clip ? { clip } : {}); }
  async hash(clip = this.app.modelClip) { return createHash("md5").update(await this.screenshotBytes(clip)).digest("hex").slice(0, 10); }
  async stable(clip = this.app.modelClip, ms = 25000, step = 250) { const t = Date.now(); let h = await this.hash(clip); while (Date.now() - t < ms) { await this.page.waitForTimeout(step); const n = await this.hash(clip); if (n === h) return h; h = n; } return h; }
  async changed(h0, fn, ms = 15000, clip, step = 30) { const t = Date.now(); while (Date.now() - t < ms) { if ((await this.hash(clip)) !== h0) return Date.now() - t; await this.page.waitForTimeout(step); } return -1; }
  async equals(h0, ms = 15000, clip, step = 30) { const t = Date.now(); while (Date.now() - t < ms) { if ((await this.hash(clip)) === h0) return Date.now() - t; await this.page.waitForTimeout(step); } return -1; }
  async structure(clip = this.app.modelClip) { return this.analyze(clip, STRUCTURE_RULE[this.app.dim]); }
  async b64(clip = this.app.modelClip) { return (await this.screenshotBytes(clip)).toString("base64"); }
  async gesture(from, vec, { button = "left", mod, n = 8, dt = 100, hover = 800, clip = this.app.modelClip } = {}) {
    const to = [from[0] + vec[0], from[1] + vec[1]];
    await this.solved(30000); await this.stable(clip, 6000, 150); const s0 = await this.structure(clip), i0 = await this.b64(clip);
    const fx = await this.drag(...from, ...to, { n, dt, button, mod, hover, fx: clip }), cam = this.dragCam, smooth = this.dragSmooth; await this.stable(clip, 6000, 150); const s1 = await this.structure(clip), i1 = await this.b64(clip);
    await this.drag(...to, ...from, { n, dt, button, mod, hover }); await this.stable(clip, 6000, 150); const s2 = await this.structure(clip), i2 = await this.b64(clip);
    const fwd = (await this.diffShots(i0, i1)).n, back = (await this.diffShots(i0, i2)).n;
    return { fx, cam, smooth, fwd, back, s0, s1, s2, shift: [s1.cx - s0.cx, s1.cy - s0.cy], backShift: Math.hypot(s2.cx - s0.cx, s2.cy - s0.cy) };
  }
  smoothEnough(m) { return !m.smooth || (m.smooth.p95 <= CAMERA_P95_MS && m.smooth.max <= CAMERA_STALL_MS && m.smooth.appLongest <= CAMERA_LONG_TASK_MS); }
  async turnsDuring(fn) { const read = () => this.page.evaluate(() => window.__cam.turns), before = await read(); await fn(); return (await read()) - before; }
  camText(m) {
    const c = m.cam, k = m.smooth;
    return `first change after ${m.fx} ms${c ? ` (in page: draw submitted after ${c.submitMs.toFixed(0)} ms, next frame at ${c.frameMs.toFixed(0)} ms)` : " (image probe)"}${k ? `; frames p50 ${k.p50.toFixed(0)} p95 ${k.p95.toFixed(0)} max ${k.max.toFixed(0)} ms, ${k.longTasks} long tasks, app script ${k.appLongest.toFixed(0)} ms max` : ""}`;
  }
  orbitVerdict(m) {
    return { pass: m.fx >= 0 && this.smoothEnough(m) && m.fwd >= 500 && m.back <= m.fwd * 0.35, text: `${this.camText(m)}; image changed ${m.fwd} px, reversing leaves ${m.back} px (${m.fwd ? Math.round(100 * m.back / m.fwd) : "-"}%)` };
  }
  panVerdict(m, vec) {
    if (m.s0.n < 50 || m.s1.n < 50) { const o = this.orbitVerdict(m); return { pass: o.pass, text: `${o.text}; structure pixels ${m.s0.n}/${m.s1.n} too few, image-diff only` }; }
    const len = Math.hypot(...m.shift), vlen = Math.hypot(...vec), cos = len ? (m.shift[0] * vec[0] + m.shift[1] * vec[1]) / (len * vlen) : 0, ratio = len / vlen;
    return { pass: m.fx >= 0 && this.smoothEnough(m) && Math.abs(cos) > 0.85 && ratio >= 0.3 && ratio <= 3 && m.backShift <= 0.25 * len + 6, text: `${this.camText(m)}; centroid shift (${m.shift.map(v => v.toFixed(1))}) cos=${cos.toFixed(2)} (${cos > 0 ? "follows" : "opposes"} the pointer) length ratio=${ratio.toFixed(2)}; ${m.backShift.toFixed(1)} px from the start after dragging back` };
  }
  async analyze(clip, rule) {
    const png = (await this.screenshotBytes(clip)).toString("base64");
    return this.page.evaluate(async ({ png, rule }) => {
      const bmp = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
      const cv = new OffscreenCanvas(bmp.width, bmp.height), cx = cv.getContext("2d"); cx.drawImage(bmp, 0, 0);
      const { data, width, height } = cx.getImageData(0, 0, bmp.width, bmp.height);
      const f = new Function("r", "g", "b", "a", `return (${rule});`);
      let n = 0, sx = 0, sy = 0, sxx = 0, syy = 0, run = 0, best = 0, minx = width, maxx = -1, miny = height, maxy = -1; const colors = new Set();
      for (let y = 0; y < height; y++) { run = 0; for (let x = 0; x < width; x++) { const i = (y * width + x) * 4; const r = data[i], g = data[i + 1], b = data[i + 2]; colors.add((r >> 4) << 8 | (g >> 4) << 4 | (b >> 4)); if (x >= 6 && y >= 6 && x < width - 6 && y < height - 6 && f(r, g, b, data[i + 3])) { n++; sx += x; sy += y; sxx += x * x; syy += y * y; run++; if (run > best) best = run; if (x < minx) minx = x; if (x > maxx) maxx = x; if (y < miny) miny = y; if (y > maxy) maxy = y; } else run = 0; } }
      const mx = n ? sx / n : 0, my = n ? sy / n : 0;
      return { n, cx: n ? mx : null, cy: n ? my : null, rms: n ? Math.sqrt(Math.max(0, sxx / n - mx * mx) + Math.max(0, syy / n - my * my)) : null, bbox: n ? [minx, miny, maxx, maxy] : null, run: best, colors: colors.size, width, height };
    }, { png, rule });
  }
  async diffShots(a64, b64, maxY = 1e9) {
    return this.page.evaluate(async ({ a64, b64, maxY }) => {
      const load = async p => { const bmp = await createImageBitmap(await (await fetch(`data:image/png;base64,${p}`)).blob()); const cv = new OffscreenCanvas(bmp.width, bmp.height), cx = cv.getContext("2d"); cx.drawImage(bmp, 0, 0); return cx.getImageData(0, 0, bmp.width, bmp.height); };
      const A = await load(a64), B = await load(b64); const pts = [];
      for (let y = 0; y < Math.min(A.height, maxY); y++) for (let x = 0; x < A.width; x++) { const i = (y * A.width + x) * 4; if (Math.abs(A.data[i] - B.data[i]) + Math.abs(A.data[i + 1] - B.data[i + 1]) + Math.abs(A.data[i + 2] - B.data[i + 2]) > 90) pts.push([x, y]); }
      if (!pts.length) return { n: 0 };
      const cx = pts.reduce((s, p) => s + p[0], 0) / pts.length, cy = pts.reduce((s, p) => s + p[1], 0) / pts.length;
      const right = pts.reduce((m, p) => p[0] > m[0] ? p : m, pts[0]), bottom = pts.reduce((m, p) => p[1] > m[1] ? p : m, pts[0]), top = pts.reduce((m, p) => p[1] < m[1] ? p : m, pts[0]);
      const quad = pts.filter(p => p[0] > cx && p[1] < cy); const q = quad.length ? quad[Math.floor(quad.length / 2)] : pts[0];
      return { n: pts.length, cx, cy, right, bottom, top, quad: q };
    }, { a64, b64, maxY });
  }
  async handleOf(option, clip = this.app.modelClip) {
    const box = this.page.getByRole("checkbox", { name: option, exact: true }).first();
    if (!(await box.count())) return null;
    const checked = await this.isOn(box);
    const snap = async () => (await this.screenshotBytes(clip)).toString("base64");
    if (!checked) { const h = await this.hash(clip); await this.tap(box); await this.changed(h, null, 15000, clip); }
    const hOn = await this.stable(clip); const on = await snap();
    await this.tap(box); const ms = await this.changed(hOn, null, 15000, clip); const hOff = await this.stable(clip); const off = await snap();
    await this.tap(box); await this.changed(hOff, null, 15000, clip); await this.stable(clip);
    if (!checked) { const h = await this.hash(clip); await this.tap(box); await this.changed(h, null, 15000, clip); }
    const d = ms >= 0 ? await this.diffShots(on, off) : { n: 0 };
    return d.n ? { ...d, clip } : null;
  }
  async soloOption(option, all) {
    for (const o of all) { const b = this.page.getByRole("checkbox", { name: o, exact: true }).first(); if (!(await b.count())) continue; const on = await this.isOn(b); if (on !== (o === option)) { const h = await this.hash(this.app.gumClip ?? this.app.modelClip); await this.tap(b); await this.changed(h, null, 4000, this.app.gumClip ?? this.app.modelClip); await this.stable(this.app.gumClip ?? this.app.modelClip, 4000, 150); } }
  }
  async drawn(clip = this.app.modelClip) { return (await this.analyze(clip, "false")).colors; }
  async shot(id) { const file = `${this.dirs.shots}/${id.replace(/[^\w.-]+/g, "_")}.png`; await this.page.screenshot({ path: file }).catch(() => {}); return file; }

  async field(label, keys = []) {
    const t = this.inspTree();
    for (const role of ["spinbutton", "textbox", "combobox", "switch", "checkbox", "slider", "button"]) {
      const l = t.getByRole(role, { name: label, exact: typeof label === "string" }).first();
      if (await l.count()) return { loc: l, role, label };
    }
    for (const k of keys) {
      const l = this.page.locator(`[id$="-inspection.${k}.input"],[id$="-inspection.${k}.select"],[id$="-inspection.${k}.toggle"]`).first();
      if (await l.count()) { const id = await l.getAttribute("id"); const role = await l.getAttribute("role") ?? (/\.select$/.test(id) ? "combobox" : /\.toggle$/.test(id) ? "switch" : "textbox"); const tag = await l.evaluate(e => e.tagName + ":" + (e.type ?? "")); return { loc: l, role: /number/.test(tag) ? "spinbutton" : role, label: k }; }
    }
    return null;
  }
  async readField(f) {
    const l = f.loc;
    if (["spinbutton", "textbox"].includes(f.role)) return (await l.inputValue().catch(async () => (await l.textContent()) ?? "")).trim();
    if (f.role === "slider") return (await l.inputValue().catch(async () => (await l.getAttribute("aria-valuenow")) ?? "")).trim();
    if (f.role === "combobox") return ((await l.textContent()) ?? "").trim();
    if (f.role === "button") return (await l.getAttribute("aria-pressed")) ?? "";
    return String(await l.isChecked().catch(async () => (await l.getAttribute("aria-checked")) ?? ""));
  }
  async options(loc) { await loc.click({ timeout: 6000 }); await this.until(async () => (await this.page.getByRole("option").count()) > 0, 3000, 40); const o = (await this.page.getByRole("option").allTextContents()).map(s => s.trim()).filter(Boolean); return o; }
  async importFile(path) {
    const surf = await this.verbSurface("importDocument", "model");
    if (!surf) return { ok: false, why: "no Import Document verb in the Actions palette or the Command panel" };
    const chooser = this.page.waitForEvent("filechooser", { timeout: 15000 }).catch(() => null);
    await surf.item.click(); const fc = await chooser;
    if (surf.kind === "command") await this.panel("Command", false);
    if (!fc) return { ok: false, why: "Import Document opened no file chooser" };
    await fc.setFiles(path); return { ok: true };
  }
  async chooseOption(loc, want, { other } = {}) {
    const o = await this.options(loc); let pick = want;
    if (typeof want === "number") pick = o[want];
    else if (other !== undefined) pick = o.find(x => x && x !== other && !/^no example$/i.test(x)) ?? o[0];
    else if (want instanceof RegExp) pick = o.filter(x => want.test(x)).sort((l, r) => l.length - r.length)[0];
    if (!pick) { await this.page.keyboard.press("Escape"); return { ok: false, options: o }; }
    const t = Date.now(); await this.fxEditArm("release"); await this.page.getByRole("option", { name: pick, exact: true }).first().click({ timeout: 6000 });
    await this.until(async () => (await this.page.getByRole("option").count()) === 0, 3000, 40);
    return { ok: true, picked: pick, options: o, ms: Date.now() - t };
  }
  async tag(loc) { await this.page.evaluate(() => document.querySelectorAll("[data-fx-target]").forEach(e => e.removeAttribute("data-fx-target"))); await loc.evaluate(e => e.setAttribute("data-fx-target", "1")); return "[data-fx-target]"; }
  async fxEditArm(from) { if (this.fxEdit && !this.fxEdit.armed) { await this.fxArm(this.fxEdit.spec, { from }); this.fxEdit.armed = true; } }
  async setField(f, v) {
    if (["spinbutton", "textbox"].includes(f.role)) { await this.fxEditArm("key"); await f.loc.fill(String(v)); await f.loc.press("Enter"); return v; }
    if (f.role === "slider") {
      const tag = await f.loc.evaluate(element => element.tagName);
      if (tag === "INPUT") {
        await this.fxEditArm("key");
        await f.loc.fill(String(v));
        await f.loc.press("Enter");
        return v;
      }
      const target = Number(v);
      if (!Number.isFinite(target)) throw Error("Slider target must be finite");
      await this.fxEditArm("key");
      for (let attempt = 0; attempt < 120; attempt++) {
        const current = Number(await this.readField(f));
        if (!Number.isFinite(current) || same(String(current), String(target))) break;
        const direction = Math.sign(target - current);
        await f.loc.press(direction > 0 ? "ArrowUp" : "ArrowDown");
        const changed = await this.until(async () => Number(await this.readField(f)) !== current, 5000, 100);
        if (changed < 0 || direction * (target - Number(await this.readField(f))) < -1e-8) break;
      }
      return v;
    }
    if (f.role === "combobox") { const r = await this.chooseOption(f.loc, typeof v === "string" && v ? new RegExp(esc(v)) : undefined, v === undefined ? { other: await this.readField(f) } : {}); return r.picked; }
    const cur = (await this.readField(f)) === "true"; if (v === undefined || v !== cur) { await this.fxEditArm("release"); await f.loc.click({ timeout: 6000 }); } return !cur;
  }
  async docRead(rowRe, label, { keys = [], group } = {}) {
    await this.toSummary(); const s = await this.selectRow(rowRe, { group });
    if (!s.ok) return { ok: false, why: s.why ?? "row not selectable" };
    const f = await this.field(label, keys); return f ? { ok: true, value: await this.readField(f), f } : { ok: false, why: `field "${label}" missing after reselect` };
  }
  editEffect() { return { any: [{ changed: "[role=tree]" }, { appears: this.app.pending.source }, { drew: true }] }; }
  async editField(rowRe, label, { keys = [], value, group, stay = false, refuse = false, max = 90000, rowAfter = null } = {}) {
    const s = stay ? { ok: true } : await this.selectRow(rowRe, { group });
    if (!s.ok) return { pass: false, observed: s.why ?? `row ${rowRe} not selectable` };
    let f = await this.field(label, keys);
    if (!f) return { pass: false, observed: `inspection field "${label}" missing; inspection="${(await this.insp()).slice(0, 160)}"` };
    const before = await this.readField(f);
    this.fxEdit = refuse ? null : { spec: this.editEffect(), armed: false };
    const t1 = Date.now(); let want, probe = { fired: false, ms: -1 };
    try { want = await this.setField(f, value); if (this.fxEdit?.armed) probe = await this.fxWait(Math.min(max, 6000)); } finally { this.fxEdit = null; await this.fxOff(); }
    const exp = String(want);
    const inputMs = refuse ? 0 : await this.until(async () => { const g = (await this.field(label, keys)) ?? f; return same(await this.readField(g), exp) || (f.role === "button" && (await this.readField(g)) !== before); }, max, 40);
    let docVal = null, docWhy = "", docAt = -1;
    if (inputMs >= 0) {
      const ms = await this.until(async () => {
        const r = await this.docRead(rowAfter && !refuse ? rowAfter(exp) : rowRe, label, { keys, group }); docWhy = r.why ?? ""; docVal = r.ok ? r.value : null;
        return r.ok && (refuse ? same(r.value, before) : same(r.value, exp) || (f.role === "button" && r.value !== before));
      }, max, 100);
      docAt = ms < 0 ? -1 : Date.now() - t1;
    }
    const effect = docAt < 0 || refuse ? -1 : this.record(probe, `edit ${label}`, docAt);
    const how = probe.fired ? `first effect in page after ${probe.ms} ms` : refuse ? "refused, no effect expected" : `probe silent, harness document re-read ${docAt} ms recorded`;
    return { pass: docAt >= 0, effectMs: effect >= 0 ? effect : undefined, observed: `"${label}" ${JSON.stringify(before)} -> ${JSON.stringify(docVal)} (wanted ${JSON.stringify(exp)}; input box after ${inputMs} ms; document re-read equal after ${docAt} ms, verification only; ${how})${docWhy ? ` ${docWhy}` : ""}` };
  }
  async alternatives() {
    return this.page.evaluate(() => [...document.querySelectorAll("[id*='framework.history.alternative.']")].map(e => ({ id: e.id.split("alternative.")[1], current: /^Current\b/.test(e.querySelector("[data-slot='tree-description']")?.textContent ?? "") })));
  }
  async clipboardText() { return this.page.evaluate(async () => { try { return await navigator.clipboard.readText(); } catch (e) { return `unreadable: ${String(e.message ?? e)}`; } }); }

  actionLabel(id) {
    const label = id === "setInteractionGranularity" ? "Set Granularity" : words(id);
    return new RegExp("^" + esc(label) + "…?$");
  }
  async paletteOpen() { return (await this.modelPanel().getByRole("button", { name: /^Clear Selection$/ }).count()) > 0; }
  windowPanel(win) { return win === "results" ? this.resultsPanel() : this.modelPanel(); }
  async openPalette(win = "model", probe = /^Clear Selection$/) {
    const panel = this.windowPanel(win), has = async () => (await panel.getByRole("button", { name: probe }).count()) > 0;
    if (await has()) return true;
    if (win === "model" && (await this.paletteOpen())) return false;
    await this.tap(panel.getByRole("button", { name: /^Actions/ }).first(), 8000);
    const rendered = async () => (await has()) || (await panel.getByRole("button", { name: /^Clear Selection$|^Select All$/ }).count()) > 0;
    await this.until(rendered, 4000, 100);
    return has();
  }
  async commandRow(label, verb) {
    await this.panel("Command", true);
    const shown = async () => (await this.until(async () => this.page.locator('[id^="command.category."]').first().isVisible().catch(() => false), 2500, 150)) >= 0;
    for (let attempt = 0; attempt < 2 && !(await shown()); attempt++) await this.btn("Command").first().click({ timeout: 4000 }).catch(() => {});
    const rows = () => this.page.locator('[id^="command."][role="treeitem"]').filter({ hasText: label });
    const formExec = () => this.page.locator(`[id^="command-"][id$=".${verb}-execute"]`);
    const formRow = async () => verb && (await formExec().count()) ? `command.${(await formExec().first().getAttribute("id")).slice(8, -8)}` : null;
    const offered = async () => (await rows().count()) > 0 || (await formRow()) !== null;
    const categories = () => this.page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]')].map(e => e.id).filter(i => /^command\.category\.[a-z-]+$/.test(i) && i !== "command.category.list"));
    await this.until(async () => (await categories()).length > 0, 6000, 150);
    for (const c of [this.commandCategory, ...(await categories())].filter(Boolean)) {
      if (!(await offered())) {
        const tab = this.page.locator(`[id="${c}"]`).first();
        if (!(await tab.count())) continue;
        await tab.click({ timeout: 3000 }).catch(() => {});
        let last = -1; await this.until(async () => { if (await offered()) return true; const n = await this.page.locator('[id^="command."][role="treeitem"]').count(); const settled = n > 0 && n === last; last = n; return settled; }, 1500, 100);
      }
      if (await rows().count()) { this.commandCategory = c; await this.revealCommandList(rows().first()); return rows().first().getAttribute("id"); }
      const form = await formRow(); if (form) { this.commandCategory = c; return form; }
    }
    return null;
  }
  async revealCommandList(row) {
    if (await row.isVisible().catch(() => false)) return;
    await this.page.locator('[id="command.category.list"]').first().click({ timeout: 3000 }).catch(() => {});
    await this.until(async () => row.isVisible().catch(() => false), 3000, 150);
  }
  async verbSurface(id, win, args = {}) {
    const label = this.actionLabel(id);
    this.verbKinds ??= new Map();
    const known = this.verbKinds.get(id);
    const viaPalette = async () => (known === undefined || known === "palette") && (await this.openPalette(win, label)) ? { kind: "palette", item: this.windowPanel(win).getByRole("button", { name: label }).first() } : null;
    const palette = await viaPalette();
    if (palette) { this.verbKinds.set(id, "palette"); return palette; }
    if (win !== "model") return null;
    const rowId = known === "history" ? null : await this.commandRow(new RegExp(label.source.replace(/\$$/, "")), id);
    if (rowId) { this.verbKinds.set(id, "command"); const row = this.page.locator(`[id="${rowId}"]`).first(); return { kind: "command", rowId, item: (await row.count()) ? row : this.page.locator(`[id="command-${rowId.slice(8)}-execute"]`).first() }; }
    await this.panel("History", true);
    const historyRow = id === "switchAlternative" && args.alternativeId ? `framework.history.alternative.${args.alternativeId}` : `framework.history.${id}`;
    const hist = this.page.locator(`[id="panel:framework.panel.history/${historyRow}"]`).first();
    await this.until(async () => (await hist.count()) > 0, 4000, 150);
    if (await hist.count()) this.verbKinds.set(id, "history");
    if (await hist.count()) return { kind: "history", item: hist};
    return null;
  }
  async actionPfx(id) { return (await this.page.evaluate(id => { const m = [...document.querySelectorAll("[id^='framework.window.']")].map(e => e.id.split(".")).find(p => p[3] === "action" && p[4] === id); return m ? m[2] : null; }, id)) ?? this.app.pfx; }
  async argIds(id) {
    if (this.surf?.kind === "command") return this.page.evaluate(prefix => [...document.querySelectorAll(`[id^="${prefix}.arg."][id$=".input"]`)].map(e => ({ k: e.id.slice(prefix.length + 5).replace(/\.input$/, ""), tag: e.tagName, role: e.getAttribute("role") ?? "", type: e.type ?? "", value: e.value ?? "" })), this.surf.rowId);
    if (this.surf?.kind === "history") return [];
    return this.page.evaluate(({ pfx, id }) => [...document.querySelectorAll(`[id^="framework.window.${pfx}.action.${id}.arg."][id$=".input"]`)].map(e => ({ k: e.id.split(".arg.")[1].replace(/\.input$/, ""), tag: e.tagName, role: e.getAttribute("role") ?? "", type: e.type ?? "", value: e.value ?? "" })), { pfx: this.pfxNow ?? this.app.pfx, id });
  }
  argLoc(id, k) { return this.page.locator(this.surf?.kind === "command" ? `[id="${this.surf.rowId}.arg.${k}.input"]` : `[id="framework.window.${this.pfxNow ?? this.app.pfx}.action.${id}.arg.${k}.input"]`); }
  execLoc(id) { return this.page.locator(this.surf?.kind === "command" ? `[id="command-${this.surf.rowId.slice("command.".length)}-execute"]` : this.surf?.kind === "history" ? `[id="panel:framework.panel.history/framework.history.${id}/framework.history.${id}.run"]` : `[id="framework.window.${this.pfxNow ?? this.app.pfx}.action.${id}.execute"]`); }
  async isDisabledControl(loc, nested = false) { return loc.evaluate((e, nested) => { const off = n => n.getAttribute("aria-disabled") === "true" || n.disabled === true; const inner = nested ? e.querySelector("button,input,select,textarea") : null; return off(e) || (inner !== null && off(inner)); }, nested).catch(() => false); }
  async runAction(id, args = {}, opts = {}) {
    try { return await this.performVerb(id, args, opts); } finally { if (this.surf?.kind === "command") await this.panel("Command", false).catch(() => {}); this.surf = null; }
  }
  async performVerb(id, given, { verify, timeout = 70000, win = "model", measure = true }) {
    const note = []; this.pfxNow = null; this.surf = null;
    const args = {}; for (const [wants, source] of Object.entries(given)) args[wants] = typeof source === "function" ? await source(this) : source;
    const pre = verify?.pre ? await verify.pre() : null;
    let restore = null; for (const o of SIDE) if (o !== "Command" && (await this.isPressed(o)) === true) restore = o;
    const surf = await this.verbSurface(id, win, args);
    if (!surf) return { pass: false, observed: `${words(id)} is offered by neither the Actions palette of the ${win} window, the Command panel nor the History panel` };
    this.surf = surf; const item = surf.item; note.push(`via ${surf.kind}`);
    if (await this.isDisabledControl(item, surf.kind === "history")) return { pass: false, observed: `${words(id)} is disabled on its ${surf.kind} surface; a disabled control cannot run; ${note.join("; ")}` };
    const armVerb = async () => { if (verify?.fx) await this.fxArm(verify.fx, {}); };
    if (surf.kind === "history") { await armVerb(); await item.click({ timeout: 8000 }); }
    else if (!(await this.execLoc(id).count())) { await item.click({ timeout: 8000 }); await this.until(async () => (await this.execLoc(id).count()) > 0, 1500, 40); }
    if (surf.kind === "palette") this.pfxNow = await this.actionPfx(id);
    const found = await this.argIds(id); note.push(`args=[${found.map(a => a.k).join(",")}]`);
    const hasForm = surf.kind !== "history" && (await this.execLoc(id).count()) > 0;
    for (const [wants, v] of Object.entries(args)) {
      if (v === undefined) { note.push(`arg ${wants} has no value`); continue; }
      const cands = wants.split("|"); let m, want = cands[0];
      for (const c of cands) { m = found.find(a => a.k === c) ?? found.find(a => a.k.toLowerCase() === c.toLowerCase()) ?? (c.length >= 3 ? found.find(a => a.k.toLowerCase().includes(c.toLowerCase())) : undefined); if (m) { want = c; break; } }
      if (!m) { note.push(`arg ${wants} missing`); continue; }
      const loc = this.argLoc(id, m.k); const idx = typeof v === "string" && /^#\d+$/.test(v) ? Number(v.slice(1)) - 1 : null;
      try {
        if (m.role === "combobox" || m.tag === "SELECT") { const r = await this.chooseOption(loc, idx !== null ? idx : v === "" || v === true ? undefined : new RegExp(esc(v), "i"), v === "" || v === true ? { other: "" } : {}); if (!r.ok) note.push(`option ${v} not in [${r.options}]`); else note.push(`${m.k}=${r.picked}`); }
        else if (m.tag === "BUTTON") { const on = (await loc.getAttribute("aria-checked")) ?? (await loc.getAttribute("aria-pressed")); if (on === null ? Boolean(v) : (on === "true") !== Boolean(v)) await loc.click(); note.push(`${m.k}=${Boolean(v)} (was ${on})`); }
        else if (m.type === "checkbox") { if ((await loc.isChecked()) !== Boolean(v)) await loc.click(); }
        else await loc.fill(String(v));
      } catch (e) { note.push(`fill ${want}: ${String(e).slice(0, 80)}`); }
    }
    for (const a of found) if ((a.role === "combobox" || a.tag === "SELECT") && !Object.keys(args).some(ks => ks.split("|").some(k => a.k.toLowerCase() === k.toLowerCase() || (k.length >= 3 && a.k.toLowerCase().includes(k.toLowerCase()))))) {
      const txt = ((await this.argLoc(id, a.k).textContent().catch(() => "")) ?? "").trim();
      if (!txt || /select|choose|^$/i.test(txt)) { const r = await this.chooseOption(this.argLoc(id, a.k), undefined, { other: "" }); note.push(`auto ${a.k}=${r.picked}`); }
    }
    const mark = this.mark(); const t = Date.now(); let closeMs = 0;
    if (hasForm) {
      const ex = this.execLoc(id); const dis = await ex.getAttribute("aria-disabled");
      if (dis === "true") { note.push("execute disabled"); await this.until(async () => (await ex.getAttribute("aria-disabled")) !== "true", 8000, 60); }
      this.execAt = Date.now(); await armVerb(); await ex.click({ timeout: 8000 });
    }
    if (surf.kind === "command") { const tc = Date.now(); await this.panel("Command", false).catch(() => {}); if (restore) await this.panel(restore, true).catch(() => {}); closeMs = Date.now() - tc; }
    let ok = true, why = "", effectMs;
    if (verify) {
      const check = () => this.until(async () => verify.post(pre), timeout, 50);
      let probe = { fired: false, ms: -1, noSpec: true }, ms;
      if (verify.fx) { const r = await this.fxAfter(check, { wait: Math.min(timeout, 20000) }); probe = r.probe; ms = r.v; await this.fxOff(); } else ms = await check();
      ok = ms >= 0;
      const harness = Math.max(0, Date.now() - t - closeMs);
      effectMs = ok ? (probe.fired ? probe.ms : harness) : undefined; why = ok ? `effect after ${effectMs} ms${probe.fired ? " (page clock)" : verify.fx ? " (probe silent: harness clock)" : " (harness clock, no probe spec)"}` : "no effect before timeout";
      if (ok && measure && !(verify.optional && !probe.fired)) this.record(probe, `palette ${id}`, harness);
    }
    else why = "unverified (caller waits for the effect)";
    const con = this.consoleSince(mark);
    if (hasForm && surf.kind === "palette" && (await this.execLoc(id).count())) await item.click({ timeout: 3000 }).catch(() => {});
    return { pass: ok && con.fatal === 0, effectMs, observed: `${why}; ${note.join("; ")}; execute ${Date.now() - t} ms; console errors ${con.errors}${con.fatal ? ` fatal ${con.fatalFirst.join(" || ")}` : ""}`, pre };
  }

  async commands() {
    await this.panel("History", true);
    const tree = this.historyPanel().getByRole("tree").filter({ hasText: /Commit Checkpoint/ }).last();
    await this.until(async () => (await tree.count()) > 0 && /Commands/i.test(await tree.innerText()), 8000, 60);
    const t = (await tree.innerText().catch(() => ""));
    const i = t.search(/Commands/i);
    return i >= 0 ? t.slice(i).split("\n").map(s => s.trim()).filter(s => s && !/^Commands$/i.test(s)) : [];
  }
  settingsPanel() { return this.page.locator("body"); }
  async settingsTab(want, tabName) {
    const tab = () => this.page.getByRole("tab", { name: tabName }).first();
    if (!(await tab().count())) { await this.btn(/^(Settings|Einstellungen)$/, false).first().click({ timeout: 8000 }); await this.until(async () => (await tab().count()) > 0, 6000, 40); }
    if ((await want().count()) === 0) await tab().click({ timeout: 8000 });
    await this.until(async () => (await want().count()) > 0, 6000, 40);
  }
  async setLanguage(name) {
    const cbs = () => this.page.getByRole("combobox", { name: /^(Language|Sprache)$/ }).first();
    if (!(await cbs().count())) await this.settingsTab(cbs, /^(General|Allgemein)$/);
    await cbs().click({ timeout: 8000 }); const opt = this.page.getByRole("option", { name: new RegExp(name) }).first();
    await this.until(async () => (await opt.count()) > 0, 4000, 40);
    const want = /Deutsch|German/.test(name) ? /^Sprache$/ : /^Language$/, t = Date.now();
    const probe = await this.effect(/Deutsch|German/.test(name) ? { appears: "Sprache" } : { gone: "Sprache" }, () => opt.click({ timeout: 8000 }), { wait: 15000, verify: () => this.until(async () => (await this.page.getByRole("combobox", { name: want }).count()) > 0, 15000, 40) });
    return probe.v < 0 ? -1 : probe.fired ? probe.ms : probe.harnessMs;
  }
  async alerts() { return this.page.evaluate(() => [...document.querySelectorAll("[role=alert]")].map(e => (e.textContent ?? "").trim()).filter(Boolean)); }
  async waitAlert(re, ms = 20000) { let hit = null; await this.until(async () => { hit = (await this.alerts()).find(t => re.test(t)) ?? null; return hit; }, ms, 40); return hit; }
  async dispatchKey(key, mods = []) { for (const m of mods) await this.page.keyboard.down(m); await this.page.keyboard.press(key); for (const m of mods.reverse()) await this.page.keyboard.up(m); }
}

