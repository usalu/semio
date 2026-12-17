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
page.on("worker", w => w.on("console", m => { const t = m.text(); if (bad.test(t)) faults.push(`worker ${t.slice(0, 300)}`); }));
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
  body = `globalThis.__nudgeInstrumented = true;\n${body}`;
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
const openCommandForm = id => openForm(page, id);
const drawRect = async (a, b) => { const pressed = await useUtility("shapeRect"); await drag(a, b); return pressed; };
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

await record("simplify diagnostic", async () => {
  const b0 = (await state()).layers;
  await useUtility("pen");
  for (const p of [[0.55, 0.35], [0.6, 0.37], [0.65, 0.35], [0.7, 0.37], [0.75, 0.35], [0.8, 0.37], [0.85, 0.35]]) await click(p);
  await key("Enter");
  const made = await waitState(s => s.layers === b0 + 1); await sleep(1500);
  await useUtility("selectDirect"); await click([0.6, 0.37]); await sleep(1500);
  const picked = await waitState(s => s.selected === 1);
  await openInspection();
  const input = inspectorNode("path.simplify");
  await inspectorReady(input);
  const field = (await input.evaluate(node => node.tagName)) === "INPUT" ? input : input.locator("input").first();
  const clear = async () => { await key("Escape"); await key("Escape"); await sleep(1500); return canvasDigest(); };
  const s0 = await state(); const d0 = await canvasDigest(); const c0 = await clear();
  await click([0.6, 0.37]); await sleep(1500);
  const sp = await state();
  await field.fill("50"); await field.press("Enter"); await sleep(2500);
  const s1 = await state(); const d1 = await canvasDigest(); const c1 = await clear();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`); await sleep(2500);
  const s2 = await state(); const d2 = await canvasDigest(); const c2 = await clear();
  await focusCanvas(); await page.keyboard.press(`${MOD}+z`); await sleep(2500);
  const s3 = await state(); const d3 = await canvasDigest();
  await focusCanvas(); await page.keyboard.press(`${MOD}+Shift+z`); await sleep(2500);
  const s4 = await state(); const d4 = await canvasDigest(); const c4 = await clear();
  await focusCanvas(); await page.keyboard.press(`${MOD}+Shift+z`); await sleep(2500);
  const s5 = await state(); const d5 = await canvasDigest();
  return { ok: false, detail: { made: made.ok, picked: picked.ok, d0, c0, d1, c1, d2, c2, d3, d4, c4, d5, states: { s0, sp, s1, s2, s3, s4, s5 } } };
});

report.faults = faults;
writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
const failed = report.results.filter(r => !r.ok);
console.log(`DONE ${locale} pass=${report.results.length - failed.length} fail=${failed.length}`);
process.exit(failed.length ? 1 : 0);
