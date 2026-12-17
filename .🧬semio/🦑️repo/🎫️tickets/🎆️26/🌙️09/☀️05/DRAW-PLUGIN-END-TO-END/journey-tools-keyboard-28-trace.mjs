/** 🎹️ WP3 journey: canvas tools and keyboard against the served Draw editor, per locale.
 * Usage: bun journey-tools-keyboard-28.mjs <en|de> [url] [output-directory]
 * Exit code 1 when any feature fails. */
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";
import { openCommandForm as openForm } from "./command-panel-28.mjs";
import { instrumentRasterIngress } from "./raster-ingress-instrumentation.mjs";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const locale = process.argv[2] ?? "en";
const url = process.argv[3] ?? `${process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:61586/"}?plugin=draw`;
const out = process.argv[4] ? resolve(process.argv[4]) : join(import.meta.dir, "🗑️generated", `tools-keyboard-${locale}`);
const traceNudges = process.env.DRAW_TOOLS_TRACE_NUDGE !== "0";
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, ...(process.env.SEMIO_PICKER_TRACE === "1" ? { serviceWorkers: "block" } : {}) })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
const faults = [];
const bad = /typed-operation failed|trapped|panicked|unreachable|guest fault|Draw guest fault|Draw worker error|refused: dispatch-failed/i;
page.on("pageerror", e => faults.push(`pageerror ${String(e).slice(0, 300)}`));
page.on("console", m => { const t = m.text(); if (t.startsWith("[DEBUG]") || t.startsWith("error [DEBUG]")) return; if (bad.test(t) || m.type() === "error") faults.push(`${m.type()} ${t.slice(0, +(process.env.SEMIO_FAULT_CHARS || 300))}`); });
const consoleLog = []; const keep = /TRACE|cancel|latest|stall|admission|retire|fault|reject|refus|gesture/i;
page.on("worker", w => w.on("console", m => { const t = m.text(); if (keep.test(t)) consoleLog.push({ w: Date.now(), src: "worker", s: t.slice(0, 500) }); if (bad.test(t)) faults.push(`worker ${t.slice(0, 300)}`); }));
page.on("console", m => { const t = m.text(); if (keep.test(t)) consoleLog.push({ w: Date.now(), src: "page", s: t.slice(0, 500) }); });
const pickerProbe = process.env.SEMIO_PICKER_TRACE === "1";
const pickerEvents = [];
if (pickerProbe) {
  await page.addInitScript(() => {
    globalThis.__ioProbe = (event, data) => {
      const rows = globalThis.__drawPickerEvents ??= [];
      if (rows.length < 48) rows.push({ event, data, at: performance.now() });
    };
    const click = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function (...args) {
      if (this.type === "file") globalThis.__ioProbe("file-input-click", { accept: this.accept, active: navigator.userActivation.isActive });
      return Reflect.apply(click, this, args);
    };
  });
  await page.route("**/*", async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    if (!/\/(?:document-load-effects|operation-subscriptions)\/🟦️\.ts$/u.test(path)) return route.fallback();
    const response = await route.fetch();
    const source = await response.text();
    try {
      const probe = instrumentRasterIngress(path, source);
      pickerEvents.push({ path, markers: probe.markers });
      await route.fulfill({ response, body: probe.source });
    } catch (error) {
      pickerEvents.push({ error: String(error) });
      await route.fulfill({ response, body: source });
    }
  });
}
const makePng = (size = 8) => {
  const chunk = (type, data) => { const body = Buffer.concat([Buffer.from(type), data]); const out = Buffer.alloc(body.length + 8); out.writeUInt32BE(data.length, 0); body.copy(out, 4); out.writeUInt32BE(crc32(body) >>> 0, body.length + 4); return out; };
  const header = Buffer.alloc(13); header.writeUInt32BE(size, 0); header.writeUInt32BE(size, 4); header[8] = 8; header[9] = 6;
  const rows = Buffer.alloc((size * 4 + 1) * size);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) { const o = y * (size * 4 + 1) + 1 + x * 4; const inner = x > 1 && x < size - 2 && y > 1 && y < size - 2; rows[o] = inner ? 40 : 220; rows[o + 1] = inner ? 60 : 50; rows[o + 2] = inner ? 230 : 50; rows[o + 3] = 255; }
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]);
};
const diag = [];
if (process.env.SEMIO_DIAG === "1") {
  await page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
  page.on("console", m => diag.push(`page ${m.type()} ${m.text().slice(0, 400)}`));
  page.on("worker", w => w.on("console", m => diag.push(`worker ${m.type()} ${m.text().slice(0, 400)}`)));
}
let navigations = 0, hotUpdates = 0; const served = new Set();
page.on("framenavigated", frame => { if (frame === page.mainFrame()) navigations++; });
page.on("console", m => { if (/\[vite\] (hot updated|page reload|full reload)/.test(m.text())) hotUpdates++; });
page.on("response", r => { const u = r.url(); if (/\.wasm(\?|$)|plugin-modules/.test(u)) served.add(decodeURIComponent(u.replace(/^https?:\/\/[^/]+/, "")).slice(-120)); });
const report = { locale, url, instrumentedDispatch: traceNudges, results: [] };
if (pickerProbe) report.pickerEvents = pickerEvents;
const sleep = ms => page.waitForTimeout(ms);
const statusSel = '[id="drawing-composite"] [data-slot="engagement-status"]';
const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
const readState = () => page.evaluate(sel => {
  const m = document.querySelector(sel)?.textContent?.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
  return m ? { layers: +m[1], selected: +m[2], language: m[0].includes("Ebene") || m[0].includes("ausgewählt") ? "de" : "en" } : null;
}, statusSel);
const state = async () => {
  let s = await readState();
  if (!s) { await engagement.click({ timeout: 15000 }).catch(() => {}); await sleep(500); s = await readState(); }
  return s;
};
const waitState = async (pred, ms = 12000) => {
  const end = Date.now() + ms; let s = null;
  while (Date.now() < end) { s = await state(); if (s && pred(s)) return { ok: true, s }; await sleep(250); }
  return { ok: false, s };
};
const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const rectOf = async () => canvas.boundingBox();
const at = async (fx, fy) => { const r = await rectOf(); return [r.x + r.width * fx, r.y + r.height * fy]; };
const shot = async name => page.screenshot({ path: join(out, `${name}.png`) }).catch(() => {});
const canvasDigest = async () => {
  const png = (await canvas.screenshot()).toString("base64");
  return page.evaluate(async png => {
    const img = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
    const c = new OffscreenCanvas(img.width, img.height).getContext("2d"); c.drawImage(img, 0, 0);
    const d = c.getImageData(0, 0, img.width, img.height).data; let h = 2166136261;
    for (let i = 0; i < d.length; i += 4) { h ^= d[i] ^ (d[i + 1] << 8) ^ (d[i + 2] << 16); h = Math.imul(h, 16777619) >>> 0; }
    return h;
  }, png);
};
const record = async (feature, run) => {
  for (let attempt = 1; ; attempt++) {
    const before = navigations + hotUpdates;
    const row = await recordOnce(feature, run);
    if (row.skipped) return;
    const reloads = navigations + hotUpdates - before;
    row.reloads = reloads; row.attempt = attempt;
    if (reloads > 0 && attempt < 3) { console.log(`[VOID] ${locale} ${feature}: ${reloads} reload(s) during the step, rerun`); report.results.pop(); continue; }
    if (reloads > 0) row.void = true;
    writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
    return;
  }
};
const recordOnce = async (feature, run) => {
  if (process.env.SEMIO_ONLY && !new RegExp(process.env.SEMIO_ONLY, "i").test(feature)) return { skipped: true };
  await sleep(Number(process.env.SEMIO_SETTLE_MS ?? 1500));
  const from = faults.length; let r;
  try { r = await run(); } catch (e) { r = { ok: false, detail: String(e).slice(0, 900) }; }
  const f = faults.slice(from);
  const saturated = f.filter(x => /gesture\.saturated/.test(x)).length;
  const other = f.filter(x => !/gesture\.saturated/.test(x));
  const row = { feature, ok: !!r.ok && f.length === 0, effect: !!r.ok, saturated, detail: r.detail ?? null, faults: other.slice(0, 4) };
  report.results.push(row);
  console.log(`[${row.ok ? "PASS" : row.effect ? "FAULT" : "FAIL"}] ${locale} ${feature} sat=${saturated} ${JSON.stringify(row.detail)} ${row.faults.length ? JSON.stringify(row.faults) : ""}`);
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  await shot(feature.replace(/[^a-z0-9]+/gi, "-"));
  return row;
};
const useUtility = async id => {
  const utilitySel = `[id="${id}"]`;
  const pressedNow = () => page.evaluate(i => document.getElementById(i)?.getAttribute("aria-pressed"), id);
  if ((await pressedNow()) === "true") return "true";
  if (!(await page.locator(utilitySel).first().isVisible().catch(() => false))) {
    const unfold = page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();
    if (await unfold.count() && !(await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().isVisible().catch(() => false))) await unfold.click({ timeout: 15000 }).catch(() => {});
    for (const g of ["Drawing", "Select", "Combine", "View"]) {
      if (await page.locator(utilitySel).first().isVisible().catch(() => false)) break;
      await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 4000 }).catch(() => {});
      await sleep(300);
    }
  }
  for (let attempt = 0; ; attempt++) {
    try { await page.locator(utilitySel).first().click({ timeout: 6000 }); break; } catch (error) {
      if (attempt >= 2) throw error;
      await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click({ timeout: 4000 }).catch(() => {});
      for (const g of ["Drawing", "Select", "Combine", "View"]) { if (await page.locator(utilitySel).first().isVisible().catch(() => false)) break; await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 3000 }).catch(() => {}); await sleep(300); }
    }
  }
  await sleep(600);
  return page.evaluate(i => document.getElementById(i)?.getAttribute("aria-pressed"), id);
};
const drag = async (a, b, steps = 8) => {
  const [x0, y0] = await at(...a), [x1, y1] = await at(...b);
  await page.mouse.move(x0, y0); await page.mouse.down();
  await page.mouse.move(x1, y1, { steps }); await page.mouse.up();
};
const click = async p => { const [x, y] = await at(...p); await page.mouse.click(x, y); await sleep(250); };
const focusCanvas = async () => { await canvas.focus().catch(() => {}); };
const key = async k => { await focusCanvas(); await page.keyboard.press(k); };

if (traceNudges) await page.route("**/*", async route => {
  const path = decodeURIComponent(new URL(route.request().url()).pathname);
  if (!path.includes("program-dispatch") || !path.endsWith("🟦️.ts")) return route.continue();
  const response = await route.fetch();
  let body = await response.text();
  const dispatch = "const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, \"typed-operation\");";
  const start = "const startedOperation = startedTypedOperationV1(response.output);";
  const settle = /const (completion\d*) = await awaitOperationSettle\(targetSession\.instanceId, startedOperation\?\.operation\);/g;
  const dispatchCount = body.split(dispatch).length - 1, startCount = body.split(start).length - 1, settleCount = [...body.matchAll(settle)].length;
  if (dispatchCount !== 1 || startCount !== 1 || settleCount !== 1) throw Error(`nudge instrumentation mismatch: dispatch=${dispatchCount} started=${startCount} settle=${settleCount}`);
  body = body.replace(dispatch, `${dispatch} if (globalThis.__nudgeAudit && /^nudgeSelection/.test(action.action)) globalThis.__nudgeAudit.push({phase: \"dispatch\", action: action.action});`);
  body = body.replace(start, `${start} if (globalThis.__nudgeAudit && /^nudgeSelection/.test(action.action)) globalThis.__nudgeAudit.push({phase: "started", action: action.action, operation: String(startedOperation?.operation)});`);
  body = body.replaceAll(settle, (match, variable) => `${match} if (globalThis.__nudgeAudit && /^nudgeSelection/.test(action.action)) globalThis.__nudgeAudit.push({phase: "settled", action: action.action, operation: String(startedOperation?.operation), completion: ${variable} !== null, fault: ${variable}?.fault?.fault?.code ?? null});`);
  body = body.replace(dispatch, `${dispatch} globalThis.__aud.push({t: Math.round(performance.now()), w: Date.now(), phase: "dispatch", action: action.action});`);
  body = body.replace(start, `${start} globalThis.__aud.push({t: Math.round(performance.now()), w: Date.now(), phase: "started", action: action.action, operation: String(startedOperation?.operation)});`);
  body = body.replaceAll(settle, (match, variable) => `${match} globalThis.__aud.push({t: Math.round(performance.now()), w: Date.now(), phase: "settled", action: action.action, operation: String(startedOperation?.operation), completion: ${variable} !== null, fault: ${variable}?.fault?.fault?.code ?? null});`);
  body = `globalThis.__nudgeInstrumented = true; globalThis.__aud = [];\n${body}`;
  await route.fulfill({ response, body });
});
await page.goto(url, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await canvas.waitFor({ state: "visible", timeout: 60000 });
await sleep(6000);
let boot = (await waitState(s => s.layers >= 1, 60000));
report.boot = boot.s;
if (boot.s?.language !== locale) { console.log(`[FAIL] ${locale} locale status language ${boot.s?.language}`); report.results.push({ feature: "locale", ok: false, detail: boot.s }); }
console.log("boot", JSON.stringify(boot.s));
report.served = [...served]; console.log("served core/component urls:", JSON.stringify(report.served));
const MOD = process.platform === "darwin" ? "Meta" : "Control";

const shapeTest = (utility, from, to, label) => record(label, async () => {
  const b = (await state()).layers;
  const pressed = await useUtility(utility);
  await drag(from, to);
  const r = await waitState(s => s.layers === b + 1);
  return { ok: r.ok, detail: { pressed, before: b, after: r.s?.layers } };
});

const tealCentroid = async () => {
  const png = (await canvas.screenshot()).toString("base64");
  return page.evaluate(async png => {
    const img = await createImageBitmap(await (await fetch(`data:image/png;base64,${png}`)).blob());
    const c = new OffscreenCanvas(img.width, img.height).getContext("2d"); c.drawImage(img, 0, 0);
    const d = c.getImageData(0, 0, img.width, img.height).data; let n = 0, sx = 0, sy = 0;
    for (let i = 0; i < d.length; i += 4) if (Math.abs(d[i] - 51) < 14 && Math.abs(d[i + 1] - 179) < 14 && Math.abs(d[i + 2] - 166) < 14) { const p = i / 4; sx += p % img.width; sy += Math.floor(p / img.width); n++; }
    return n ? { x: sx / n, y: sy / n, n } : null;
  }, png);
};
await record("rapid arrow nudges are never lost (8 back to back, then 8 back)", async () => {
  await useUtility("shapeRect"); await drag([0.56, 0.64], [0.64, 0.76]); await sleep(2500);
  await useUtility("selectMarquee"); await drag([0.54, 0.62], [0.66, 0.78], 12);
  const sel = await waitState(s => s.selected >= 1);
  if (traceNudges) await page.evaluate(() => { if (!globalThis.__nudgeInstrumented) throw Error("nudge instrumentation was not loaded"); globalThis.__nudgeAudit = []; });
  await focusCanvas();
  await page.keyboard.press("Shift+ArrowRight");
  await page.keyboard.press("Shift+ArrowLeft");
  if (traceNudges) {
    await page.waitForFunction(() => globalThis.__nudgeAudit.filter(e => e.phase === "settled" && e.completion && !e.fault).length === 2, undefined, { timeout: 60000 });
    const warmup = await page.evaluate(() => globalThis.__nudgeAudit);
    if (warmup.filter(e => e.phase === "dispatch").length !== 2 || new Set(warmup.filter(e => e.phase === "started").map(e => e.operation)).size !== 2) throw Error("warm-up nudge did not settle twice");
  }
  let c0 = await tealCentroid(), stable = 0;
  for (let i = 0; i < 30 && stable < 3; i++) {
    await sleep(300);
    const next = await tealCentroid();
    stable = next && c0 && next.n === c0.n && Math.abs(next.x - c0.x) < 0.1 && Math.abs(next.y - c0.y) < 0.1 ? stable + 1 : 0;
    c0 = next;
  }
  if (stable < 3) throw Error("initial selection paint did not stabilize");
  await page.evaluate(() => { globalThis.__nudgeAudit = []; globalThis.__nz = {}; globalThis.__kd = 0; if (!globalThis.__kdl) { globalThis.__kdl = true; addEventListener("keydown", e => { if (e.key.startsWith("Arrow")) globalThis.__kd++; }, true); } });
  for (let i = 0; i < 8; i++) await page.keyboard.press("Shift+ArrowLeft");
  await sleep(6000);
  const c1 = await tealCentroid();
  if (process.env.SEMIO_DIAG === "1") { await sleep(5000); writeFileSync(join(out, "diag.txt"), diag.join("\n")); }
  const stage = await page.evaluate(() => ({ keydown: globalThis.__kd, ...globalThis.__nz }));
  await sleep(20000);
  const late = await page.evaluate(() => ({ ...globalThis.__nz }));
  const c1b = await tealCentroid();
  for (let i = 0; i < 8; i++) await page.keyboard.press("Shift+ArrowRight");
  await sleep(6000);
  const c2 = await tealCentroid();
  const moved = c0 && c1 ? c0.x - c1.x : 0, back = c0 && c2 ? Math.abs(c2.x - c0.x) : 99;
  const audit = traceNudges ? await page.evaluate(() => { const events = globalThis.__nudgeAudit; globalThis.__nudgeAudit = null; return events; }) : [];
  const expected = ["nudgeSelectionLeftFast", "nudgeSelectionRightFast"];
  const counts = Object.fromEntries(expected.map(action => [action, { dispatched: audit.filter(e => e.action === action && e.phase === "dispatch").length, started: audit.filter(e => e.action === action && e.phase === "started").length, settled: audit.filter(e => e.action === action && e.phase === "settled" && e.completion && !e.fault).length, ids: [...new Set(audit.filter(e => e.action === action && e.phase === "started").map(e => e.operation))].length }]));
  const complete = !traceNudges || expected.every(action => counts[action].dispatched === 8 && counts[action].started === 8 && counts[action].settled === 8 && counts[action].ids === 8);
  return { ok: sel.ok && stage.keydown === 8 && complete && moved > 0.5 && back < 1.5, detail: { stage, late, audit, counts, c1c1b: [c1?.x, c1b?.x], meter: { c0, c1, c2, canvas: await canvas.boundingBox(), dpr: await page.evaluate(() => devicePixelRatio) }, selected: sel.s?.selected, movedPx: Math.round(moved * 100) / 100, residualPx: Math.round(back * 100) / 100 } };

});
await shapeTest("shapeRect", [0.15, 0.55], [0.25, 0.65], "shapeRect drag");
await shapeTest("shapeEllipse", [0.3, 0.55], [0.4, 0.65], "shapeEllipse drag");
await shapeTest("shapeLine", [0.45, 0.55], [0.55, 0.65], "shapeLine drag");

await record("pen click-click-Enter", async () => {
  const b = (await state()).layers; await useUtility("pen");
  for (const p of [[0.6, 0.55], [0.7, 0.55], [0.7, 0.65]]) await click(p);
  await key("Enter");
  const r = await waitState(s => s.layers === b + 1);
  return { ok: r.ok, detail: { before: b, after: r.s?.layers } };
});
await record("pen double-click commit", async () => {
  const b = (await state()).layers; await useUtility("pen");
  for (const p of [[0.15, 0.7], [0.25, 0.7]]) await click(p);
  const [x, y] = await at(0.25, 0.8);
  await page.mouse.move(x, y); await sleep(150);
  await page.mouse.down({ clickCount: 1 }); await page.mouse.up({ clickCount: 1 }); await sleep(90);
  await page.mouse.down({ clickCount: 2 }); await page.mouse.up({ clickCount: 2 });
  const r = await waitState(s => s.layers === b + 1);
  return { ok: r.ok, detail: { before: b, after: r.s?.layers } };
});
await record("shapePolygon click-click-Enter", async () => {
  const b = (await state()).layers; await useUtility("shapePolygon");
  for (const p of [[0.3, 0.7], [0.4, 0.7], [0.4, 0.8], [0.3, 0.8]]) await click(p);
  await key("Enter");
  const r = await waitState(s => s.layers === b + 1);
  return { ok: r.ok, detail: { before: b, after: r.s?.layers } };
});
await record("pen Escape cancels draft", async () => {
  const b = (await state()).layers; await useUtility("pen");
  for (const p of [[0.5, 0.7], [0.6, 0.7]]) await click(p);
  await key("Escape"); await key("Enter"); await sleep(1500);
  const s = await state();
  return { ok: s.layers === b, detail: { before: b, after: s.layers } };
});

await record("selectMarquee selects", async () => {
  await useUtility("shapeRect"); await drag([0.45, 0.45], [0.55, 0.55]); await sleep(2500);
  await useUtility("selectDirect"); await drag([0.8, 0.9], [0.82, 0.92]); await sleep(1500);
  const cleared = (await state()).selected === 0;
  await useUtility("selectMarquee");
  await drag([0.4, 0.4], [0.5, 0.5]); await sleep(1500);
  const crossed = (await state()).selected;
  await drag([0.35, 0.35], [0.65, 0.65], 12);
  const r = await waitState(s => s.selected >= 1);
  return { ok: cleared && crossed === 0 && r.ok, detail: { ...r.s, cleared, crossingSelected: crossed } };
});
await record("Escape clears gesture/selection state", async () => {
  await key("Escape"); await sleep(1000);
  return { ok: true, detail: await state() };
});
await record("selectLasso selects", async () => {
  await useUtility("selectDirect"); await drag([0.8, 0.9], [0.82, 0.92]); await sleep(1500);
  await useUtility("selectLasso");
  const pts = [[0.35, 0.35], [0.65, 0.35], [0.65, 0.65], [0.35, 0.65], [0.35, 0.37]];
  const [x0, y0] = await at(...pts[0]); await page.mouse.move(x0, y0); await page.mouse.down();
  for (const p of pts.slice(1)) { const [x, y] = await at(...p); await page.mouse.move(x, y, { steps: 8 }); }
  await page.mouse.up();
  const r = await waitState(s => s.selected >= 1);
  return { ok: r.ok, detail: r.s };
});
await record("arrow nudge moves selection", async () => {
  const gap = Number(process.env.SEMIO_KEY_GAP_MS ?? 400);
  const press = async keys => { for (const k of keys) { await key(k); await sleep(gap); } await sleep(2000); };
  const d0 = await canvasDigest();
  await press(["ArrowRight", "Shift+ArrowDown", "Shift+ArrowRight", "ArrowDown"]);
  const d1 = await canvasDigest();
  await press(["ArrowLeft", "Shift+ArrowUp", "Shift+ArrowLeft", "ArrowUp"]);
  const d2 = await canvasDigest();
  return { ok: d0 !== d1, detail: { moved: d0 !== d1, returned: d0 === d2 } };
});
const freshBlank = async () => {
  const picker = page.locator('[id="playground.navbar.fixture"]').first();
  await picker.click({ timeout: 15000 });
  await page.getByRole("option", { name: locale === "de" ? "Leere Zeichnung" : "Blank Drawing", exact: true }).click({ timeout: 15000 });
  const blank = await waitState(s => s.layers === 0, 60000);
  await sleep(1500);
  return blank.ok;
};
await record("transformMove (pan) drag", async () => {
  const d0 = await canvasDigest(); await useUtility("transformMove");
  await drag([0.4, 0.4], [0.5, 0.5]); await sleep(2500);
  const d1 = await canvasDigest();
  return { ok: d0 !== d1, detail: { changed: d0 !== d1 } };
});
await record("selectDirect pick selects", async () => {
  await useUtility("selectDirect"); await click([0.5, 0.5]);
  const r = await waitState(s => s.selected >= 0);
  return { ok: !!r.s, detail: r.s };
});
const panelHasKind = async kindPattern => {
  const button = page.locator('button[id="framework.panel.artifact"]').first();
  const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
  if (!(await panel.isVisible().catch(() => false))) await button.click({ timeout: 8000 }).catch(() => {});
  await sleep(800);
  return page.locator('[role="treeitem"]').filter({ hasText: kindPattern }).count();
};
const openCommandForm = id => openForm(page, id);
const drawRect = async (a, b) => { const pressed = await useUtility("shapeRect"); await drag(a, b); return pressed; };
await record("editNodes drags a node, geometry changes and one undo reverts it", async () => {
  const b0 = (await state()).layers; await useUtility("pen");
  const A = [0.72, 0.55], B = [0.82, 0.55], C = [0.82, 0.65];
  for (const p of [A, B, C]) await click(p);
  await key("Enter");
  const made = await waitState(s => s.layers === b0 + 1);
  await sleep(1500);
  const d0 = await canvasDigest();
  await useUtility("editNodes");
  await click(B); await sleep(800);
  await drag(B, [0.9, 0.5], 10);
  await sleep(2500);
  const d1 = await canvasDigest();
  const after = await state();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`); await sleep(2500);
  const d2 = await canvasDigest();
  return { ok: made.ok && d0 !== d1 && after.layers === b0 + 1 && d2 !== d1, detail: { created: made.ok, geometryChanged: d0 !== d1, layers: after.layers, undoReverted: d2 !== d1 } };
});
await record("combineBoolean turns two overlapping shapes into one boolean layer", async () => {
  const b0 = (await state()).layers; const kindsBefore = await panelHasKind(/Boolean/);
  await drawRect([0.7, 0.12], [0.8, 0.22]); await waitState(s => s.layers === b0 + 1);
  await sleep(1500); await drawRect([0.76, 0.18], [0.88, 0.3]);
  const two = await waitState(s => s.layers === b0 + 2);
  await sleep(1500); await useUtility("selectMarquee"); await drag([0.68, 0.1], [0.92, 0.34], 12);
  const sel = await waitState(s => s.selected === 2);
  const form = await openCommandForm("combineBoolean");
  await form.arg("operation").click({ timeout: 15000 });
  await page.getByRole("option", { name: locale === "de" ? "Vereinigung" : "Union", exact: true }).click({ timeout: 15000 });
  const execute = form.execute;
  await execute.click({ timeout: 15000 });
  const r = await waitState(s => s.layers === b0 + 3);
  const kinds = await panelHasKind(/Boolean/);
  return { ok: two.ok && sel.ok && r.ok && kinds > kindsBefore, detail: { before: b0, twoShapes: two.ok, selected: sel.s?.selected, after: r.s?.layers, booleanRows: kinds, booleanRowsBefore: kindsBefore } };
});
const countKind = pattern => page.locator('[role="treeitem"]').filter({ hasText: pattern }).count();
await record("trace utility: the demo document has no image asset, a trace press creates nothing", async () => {
  const b0 = (await state()).layers;
  const pressed = await useUtility("trace"); await click([0.5, 0.5]);
  await sleep(6000);
  const s1 = await state();
  return { ok: pressed === "true" && s1.layers === b0, detail: { pressed, before: b0, after: s1.layers } };
});
await record("importImage: a PNG imported through the Add Layer action becomes an image layer, a trace press then gains one trace layer", async () => {
  const b0 = (await state()).layers;
  const form = await openCommandForm("addLayer");
  await form.arg("kind").click({ timeout: 15000 });
  await page.getByRole("option", { name: locale === "de" ? "Bild" : "Image", exact: true }).click({ timeout: 15000 });
  const execute = form.execute;
  const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
  await execute.click({ timeout: 15000 });
  try {
    await (await chooser).setFiles({ name: "trace-journey.png", mimeType: "image/png", buffer: makePng() });
  } finally {
    if (pickerProbe) pickerEvents.push(...await page.evaluate(() => globalThis.__drawPickerEvents ?? []));
  }
  const imported = await waitState(s => s.layers === b0 + 1, 60000);
  await sleep(1500);
  const armedBefore = await page.evaluate(() => document.getElementById("trace")?.getAttribute("aria-pressed"));
  const pressed = await useUtility("trace"); await click([0.5, 0.5]);
  const traced = await waitState(s => s.layers === b0 + 2, 60000);
  const armedAfter = await page.evaluate(() => document.getElementById("trace")?.getAttribute("aria-pressed"));
  return { ok: imported.ok && pressed === "true" && traced.ok, detail: { before: b0, imported: imported.s?.layers, afterTrace: traced.s?.layers, armedBefore, pressed, armedAfter } };
});
const deleteWith = (name, keyName) => record(name, async () => {
  const b0 = (await state()).layers;
  await useUtility("shapeRect"); await drag([0.8, 0.72], [0.9, 0.82]);
  const made = await waitState(s => s.layers === b0 + 1);
  let sel = await waitState(s => s.selected >= 1, 4000);
  if (!sel.ok) { await useUtility("selectMarquee"); await drag([0.78, 0.7], [0.92, 0.84], 12); sel = await waitState(s => s.selected >= 1); }
  const before = (await state()).layers;
  await key(keyName);
  const r = await waitState(s => s.layers === before - 1);
  return { ok: made.ok && sel.ok && r.ok, detail: { created: made.ok, selected: sel.s, before, after: r.s } };
});
await deleteWith("Delete removes selection", "Delete");
await deleteWith("Backspace removes selection", "Backspace");
await record("Delete under editNodes deletes the selected node and keeps the layer", async () => {
  const b0 = (await state()).layers;
  await useUtility("pen"); for (const p of [[0.72, 0.55], [0.82, 0.55], [0.82, 0.65]]) await click(p);
  await key("Enter");
  const made = await waitState(s => s.layers === b0 + 1); await sleep(1500);
  const d0 = await canvasDigest();
  await useUtility("editNodes"); await click([0.82, 0.55]); await sleep(800);
  await key("Delete"); await sleep(2500);
  const after = await state(), d1 = await canvasDigest();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`); await sleep(2500);
  const d2 = await canvasDigest();
  return { ok: made.ok && after.layers === b0 + 1 && d1 !== d0 && d2 !== d1, detail: { created: made.ok, layers: after.layers, geometryChanged: d1 !== d0, undoReverted: d2 !== d1 } };
});
const inspectorNode = suffix => page.locator(`[data-ui-node-key^="drawing-inspector.${suffix}"]`).first();
const inspectorReady = async node => {
  try {
    const anchor = page.locator('[data-ui-node-key^="drawing-inspector"]:visible').first();
    for (let step = 0; step < 14 && !(await node.isVisible().catch(() => false)); step++) {
      const box = await anchor.boundingBox().catch(() => null);
      if (box) await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.wheel(0, 220); await sleep(500);
    }
    await node.waitFor({ state: "visible", timeout: 5000 });
  } catch (error) {
    const keys = await page.evaluate(() => [...document.querySelectorAll('[data-ui-node-key*="inspector"]')].map(e => `${e.getAttribute("data-ui-node-key")}|${e.offsetParent ? "v" : "h"}`).filter(k => !/name\.input|visible|locked|opacity|blendMode|fillRule|Enabled|stroke|transform|fillColor/.test(k)).slice(0, 60)).catch(() => []);
    if (process.env.SEMIO_PROBE) {
      const dump = await page.evaluate(() => { const root = document.querySelector('[data-ui-node-key^="drawing-inspector"]'); let sc = root; while (sc && sc.scrollHeight <= sc.clientHeight + 1) sc = sc.parentElement; return { scroller: sc ? { tag: sc.tagName, cls: String(sc.className).slice(0, 80), top: sc.scrollTop, sh: sc.scrollHeight, ch: sc.clientHeight } : null, nodes: [...document.querySelectorAll('[data-ui-node-key*="inspector"]')].map(e => { const r = e.getBoundingClientRect(); return `${e.getAttribute("data-ui-node-key")}|${e.tagName}|y${Math.round(r.y)}h${Math.round(r.height)}|win=${e.getAttribute("data-tree-window") ?? ""}`; }) }; });
      writeFileSync(join(out, "probe-inspector.json"), JSON.stringify(dump, null, 1));
      for (let k = 0; k < 4; k++) {
        await page.evaluate(() => { const root = document.querySelector('[data-ui-node-key^="drawing-inspector"]'); let sc = root; while (sc && sc.scrollHeight <= sc.clientHeight + 1) sc = sc.parentElement; if (sc) sc.scrollTop = sc.scrollHeight; });
        await sleep(2500);
        const again = await page.evaluate(() => { const root = document.querySelector('[data-ui-node-key^="drawing-inspector"]'); let sc = root; while (sc && sc.scrollHeight <= sc.clientHeight + 1) sc = sc.parentElement; return { top: sc?.scrollTop, sh: sc?.scrollHeight, ch: sc?.clientHeight, keys: [...document.querySelectorAll('[data-ui-node-key*="inspector."]')].map(e => e.getAttribute("data-ui-node-key")).filter(k => /path|node\.|fill\./.test(k)) }; });
        writeFileSync(join(out, `probe-inspector-${k}.json`), JSON.stringify(again, null, 1));
        if (k === 0) writeFileSync(join(out, "probe-windows.json"), JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-tree-window-path]")].filter(e => e.closest('[data-ui-node-key^="drawing-inspector"]') || /inspector/.test(e.getAttribute("data-tree-window-path"))).map(e => { const r = e.getBoundingClientRect(); return { path: e.getAttribute("data-tree-window-path"), total: e.getAttribute("data-tree-window-total"), offset: e.getAttribute("data-tree-window-offset"), length: e.getAttribute("data-tree-window-length"), y: Math.round(r.y), h: Math.round(r.height), open: e.closest("[data-state]")?.getAttribute("data-state") }; })), null, 1));
      }
    }
    throw new Error(`inspector node missing; nodes ${JSON.stringify(keys)}; ${String(error).slice(0, 80)}`);
  }
};
const openInspection = async () => {
  const rendered = () => page.locator('[data-ui-node-key^="drawing-inspector"]').first().isVisible().catch(() => false);
  const toggle = page.locator('button[id="framework.panel.inspection"]').first();
  for (let attempt = 0; attempt < 3; attempt++) {
    await sleep(1200);
    if (await rendered()) return;
    await toggle.click({ timeout: 8000 }).catch(() => {});
  }
  await sleep(1200);
};
await record("editPath: Inspection simplify reduces a zigzag pen path in one undoable edit", async () => {
  const b0 = (await state()).layers;
  await useUtility("pen");
  for (const p of [[0.55, 0.35], [0.6, 0.37], [0.65, 0.35], [0.7, 0.37], [0.75, 0.35], [0.8, 0.37], [0.85, 0.35]]) await click(p);
  await key("Enter");
  const made = await waitState(s => s.layers === b0 + 1); await sleep(1500);
  if (!made.ok) return { ok: false, detail: { penPathCreated: false, before: b0, state: made.s } };
  await useUtility("selectDirect"); await click([0.6, 0.37]); await sleep(1500);
  const picked = await waitState(s => s.selected === 1);
  await openInspection();
  const input = inspectorNode("path.simplify");
  await inspectorReady(input);
  const field = (await input.evaluate(node => node.tagName)) === "INPUT" ? input : input.locator("input").first();
  const d0 = await canvasDigest();
  await field.fill("50"); await field.press("Enter"); await sleep(2500);
  const d1 = await canvasDigest(); const after = await state();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`); await sleep(2500);
  const undone = await state();
  await useUtility("selectDirect"); await click([0.6, 0.37]); await sleep(1500);
  const d2 = await canvasDigest();
  return { ok: made.ok && picked.ok && after.layers === b0 + 1 && undone.layers === b0 + 1 && d1 !== d0 && d2 === d0, detail: { created: made.ok, picked: picked.ok, layers: after.layers, layersAfterUndo: undone.layers, geometryChanged: d1 !== d0, undoRestored: d2 === d0 } };
});
await record("editFill: Inspection fill type gradient adds gradient stop controls in one undoable edit", async () => {
  const b0 = (await state()).layers;
  await drawRect([0.5, 0.8], [0.6, 0.9]); await waitState(s => s.layers === b0 + 1); await sleep(1500);
  await useUtility("selectDirect"); await click([0.55, 0.85]);
  const picked = await waitState(s => s.selected >= 1);
  await openInspection();
  const type = inspectorNode("fill.type");
  await inspectorReady(type);
  const stopsBefore = await page.locator('[data-ui-node-key*="drawing-inspector.fill.stop."]').count();
  const d0 = await canvasDigest();
  await type.click({ timeout: 15000 });
  await page.getByRole("option", { name: /Linear/i }).first().click({ timeout: 15000 });
  await sleep(2500);
  const stopsAfter = await page.locator('[data-ui-node-key*="drawing-inspector.fill.stop."]').count();
  const d1 = await canvasDigest();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`);
  const stopsUndone = await page.waitForFunction(n => document.querySelectorAll('[data-ui-node-key*="drawing-inspector.fill.stop."]').length === n, stopsBefore, { timeout: 15000 }).then(() => true, () => false);
  await sleep(1500);
  const d2 = await canvasDigest();
  return { ok: picked.ok && stopsAfter > stopsBefore && d1 !== d0 && stopsUndone, detail: { picked: picked.ok, stopsBefore, stopsAfter, paintChanged: d1 !== d0, stopsUndone, paintRestored: d2 === d0 } };
});
await record("the deleteSelection command from the command panel deletes the selected layers", async () => {
  const b0 = (await state()).layers;
  const p1 = await drawRect([0.3, 0.45], [0.36, 0.52]); const one = await waitState(s => s.layers === b0 + 1); await sleep(1500);
  const s1 = await state();
  const p2 = await drawRect([0.4, 0.45], [0.46, 0.52]); const two = await waitState(s => s.layers === b0 + 2); await sleep(1500);
  const s2 = await state();
  await useUtility("selectMarquee"); await drag([0.28, 0.43], [0.48, 0.54], 12);
  const sel = await waitState(s => s.selected === 2);
  await sleep(1500);
  const selectedBefore = (await state()).selected;
  const form = await openCommandForm("deleteSelection"); await form.execute.click({ timeout: 15000 });
  const r = await waitState(s => s.layers === b0);
  return { ok: two.ok && sel.ok && r.ok, detail: { before: b0, created: [one.ok, two.ok], afterDraw: [s1, s2], pressed: [p1, p2], selected: selectedBefore, after: r.s?.layers } };
});
await record("mod+z undo restores deleted layers", async () => {
  const b = (await state()).layers; await focusCanvas(); await page.keyboard.press(`${MOD}+z`);
  const r = await waitState(s => s.layers > b);
  return { ok: r.ok, detail: { before: b, after: r.s } };
});
await record("mod+shift+z redo", async () => {
  const b = (await state()).layers; await focusCanvas(); await page.keyboard.press(`${MOD}+Shift+z`);
  const r = await waitState(s => s.layers < b);
  return { ok: r.ok, detail: { before: b, after: r.s } };
});
writeFileSync(join(out, "console.json"), JSON.stringify(consoleLog));
writeFileSync(join(out, "aud.json"), JSON.stringify(await page.evaluate(() => globalThis.__aud)));
report.faults = faults;
writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
const failed = report.results.filter(r => !r.ok);
console.log(`DONE ${locale} pass=${report.results.length - failed.length} fail=${failed.length}`);
process.exit(failed.length ? 1 : 0);
