/** 🎹️ WP3 journey: canvas tools and keyboard against the served Draw editor, per locale.
 * Usage: bun journey-tools-keyboard-28.mjs <en|de> [url] [output-directory]
 * Exit code 1 when any feature fails. */
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
import { deflateSync, crc32 } from "node:zlib";
import { openCommandForm as openForm } from "./command-panel-28.mjs";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const locale = process.argv[2] ?? "en";
const url = process.argv[3] ?? `${process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:61586/"}?plugin=draw`;
const out = process.argv[4] ? resolve(process.argv[4]) : join(import.meta.dir, "🗑️generated", `editor-isolated-${locale}`);
const traceNudges = process.env.DRAW_TOOLS_TRACE_NUDGE !== "0";
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
const routeTrace = process.env.DRAW_PEN_ROUTE_TRACE === "1";
const routeEvidence = { scripts: [], modules: [], events: [], logs: [], errors: [] };
if (routeTrace) {
  await page.addInitScript(() => {
    const describe = target => target instanceof Element ? { tag: target.tagName, id: target.id, role: target.getAttribute("role"), node: target.getAttribute("data-ui-node-key") } : { type: String(target) };
    for (const method of ["stopPropagation", "stopImmediatePropagation", "preventDefault"]) {
      const original = Event.prototype[method];
      Event.prototype[method] = function (...args) {
        if (this.type === "keydown" && this.key === "Escape") console.log("[PEN-ROUTE-EVENT]", JSON.stringify({ key: this.key, method, eventPhase: this.eventPhase, owner: describe(this.currentTarget), stack: new Error().stack?.split(String.fromCharCode(10)).slice(1, 7) }));
        return Reflect.apply(original, this, args);
      };
    }
    for (const phase of [true, false]) window.addEventListener("keydown", event => {
      if (!["Escape", "Enter"].includes(event.key)) return;
      const sample = { key: event.key, phase: phase ? "capture" : "bubble", defaultPrevented: event.defaultPrevented, target: describe(event.target), active: describe(document.activeElement) };
      console.log("[PEN-ROUTE-EVENT]", JSON.stringify(sample));
      if (phase) queueMicrotask(() => console.log("[PEN-ROUTE-AFTER]", JSON.stringify({ ...sample, defaultPrevented: event.defaultPrevented })));
    }, phase);
  });
  page.on("console", message => { const text = message.text(); if (text.startsWith("[PEN-ROUTE-EVENT]") || text.startsWith("[PEN-ROUTE-AFTER]")) routeEvidence.events.push(text); else if (text.startsWith("[PEN-ROUTE-HOST]")) routeEvidence.logs.push(text); });
  page.on("response", response => { if (response.request().resourceType() === "script") { const url = new URL(response.url()); routeEvidence.scripts.push(url.origin + url.pathname); } });
  await page.route("**/*", async route => {
    const request = route.request();
    if (request.resourceType() !== "script" || !decodeURIComponent(new URL(request.url()).pathname).includes("document-transfer-ref")) return route.continue();
    try {
    const response = await route.fetch();
    const source = await response.text();
    if (!source.includes("handleAppKeydown") || !source.includes("canvasEscape") || !source.includes("utilityGenerationFor")) return route.fulfill({ response });
    const entry = { url: new URL(route.request().url()).origin + new URL(route.request().url()).pathname, focusedCanvasEscape: source.includes("focusedCanvasEscape"), replacements: {} };
    let body = source;
    const replace = (name, pattern, replacement) => { let count = 0; body = body.replace(pattern, (...args) => { count++; return replacement(...args); }); entry.replacements[name] = count; };
    replace("entry", /if \(event\.defaultPrevented \|\| controlOwnsKeyboardEvent\(event\)\)/, match => `if (event.key === "Escape" || event.key === "Enter") console.log("[PEN-ROUTE-HOST]", JSON.stringify({ stage: "entry", key: event.key, defaultPrevented: event.defaultPrevented, controlOwns: controlOwnsKeyboardEvent(event), session: !!session })); ${match}`);
    replace("decision", /(const focusedCanvasEscape\s*=[^;]+;)/, match => `${match} if (event.key === "Escape") console.log("[PEN-ROUTE-HOST]", JSON.stringify({ stage: "decision", focusedCanvasEscape, focusedWindowId, mounted, scopeKinds, activeWindowId: activeWindowIdRef.current, activeUtility: activeUtilityByWindowIdRef.current, activeTool: activeToolIdRef.current, bindings: keyApp.keybindings.filter(binding => binding.action.action === "canvasEscape").map(binding => ({ action: binding.action.action, keys: binding.keys, chords: effectiveChordsV1(binding.keys, binding.action.action, uiKeybindingOverrides), matches: effectiveChordsV1(binding.keys, binding.action.action, uiKeybindingOverrides).map(chord => ({ chord, matches: keyboardEventMatchesChord(event, chord), reserved: reservedChords.has(chord) })) })) }));`);
    replace("dispatch", /(const dispatchKey\s*=\s*\(\)\s*=>[^;]+;)/, match => `${match} if (event.key === "Escape" || event.key === "Enter") console.log("[PEN-ROUTE-HOST]", JSON.stringify({ stage: "dispatch", action: binding.action.action, targetWindowId, route: route.kind }));`);
    if (process.env.DRAW_PEN_BASELINE_ESCAPE === "1") {
      replace("baseline", /event\.key === "Escape" && !focusedCanvasEscape/, () => 'event.key === "Escape"');
      if (entry.replacements.baseline !== 1) throw Error("The baseline Escape branch was not found");
    }
    routeEvidence.modules.push(entry);
    return await route.fulfill({ response, body });
    } catch (error) { routeEvidence.errors.push(String(error)); await route.continue().catch(() => {}); }
  });
}

const faults = [];
const bad = /typed-operation failed|trapped|panicked|unreachable|guest fault|Draw guest fault|Draw worker error|refused: dispatch-failed/i;
page.on("pageerror", e => faults.push(`pageerror ${String(e).slice(0, 300)}`));
page.on("console", m => { const t = m.text(); if (t.startsWith("[DEBUG]") || t.startsWith("error [DEBUG]")) return; if (bad.test(t) || m.type() === "error") faults.push(`${m.type()} ${t.slice(0, +(process.env.SEMIO_FAULT_CHARS || 300))}`); });
page.on("worker", w => w.on("console", m => { const t = m.text(); if (bad.test(t)) faults.push(`worker ${t.slice(0, 300)}`); }));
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
const freshBlank = async () => {
  const picker = page.locator('[id="playground.navbar.fixture"]').first();
  await picker.click({ timeout: 15000 });
  await page.getByRole("option", { name: locale === "de" ? "Leere Zeichnung" : "Blank Drawing", exact: true }).click({ timeout: 15000 });
  const blank = await waitState(s => s.layers === 0, 60000);
  await sleep(1500);
  return blank.ok;
};
const openCommandForm = id => openForm(page, id);
const drawRect = async (a, b) => { const pressed = await useUtility("shapeRect"); await drag(a, b); return pressed; };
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

const requireState = async (predicate, description) => {
  const result = await waitState(predicate);
  if (!result.ok) throw Error(`${description}: ${JSON.stringify(result.s)}`);
  return result.s;
};
const blank = async () => { if (!await freshBlank()) throw Error("blank fixture did not load"); };
const only = process.env.DRAW_EDITOR_ISOLATED ?? "all";
if (!["all", "escape-immediate", "escape-delayed", "pen-commit", "simplify", "delete", "delete-keys"].includes(only)) throw Error(`unknown DRAW_EDITOR_ISOLATED ${only}`);
const isolated = (name, fn) => only === "all" || only === name ? record(`isolated ${name}`, fn) : Promise.resolve();
for (const mode of ["escape-immediate", "escape-delayed", "pen-commit"]) await isolated(mode, async () => {
  await blank();
  if (await useUtility("pen") !== "true") throw Error("Pen was not activated");
  const surface = page.locator('[id="drawing-composite"]');
  const panes = [
    ["window-engagement-body", "engagement.toggle"],
    ["window-search-body", "search.toggle"],
    ["window-measures-body", "measures.fold"],
    ["utility-bar-body", "utilityBar.fold"],
  ];
  for (const [slot, id] of panes) {
    const body = surface.locator(`[data-slot="${slot}"]`).first();
    if (await body.isVisible()) {
      await surface.locator(`[id$=".${id}"]`).first().click({ timeout: 5000 });
      await body.waitFor({state: "hidden", timeout: 5000});
    }
  }
  await click([0.45, 0.55]); await click([0.54, 0.51]); await click([0.60, 0.60]);
  const openPanes = [];
  for (const [slot] of panes) if (await surface.locator(`[data-slot="${slot}"]`).first().isVisible()) openPanes.push(slot);
  if (openPanes.length) throw Error(`Paned fixture still open: ${openPanes.join(", ")}`);
  if (mode !== "pen-commit") await key("Escape");
  const delay = mode === "escape-delayed" ? 2500 : 0;
  if (delay) await sleep(delay);
  await key("Enter"); await sleep(2500);
  const afterEnter = await state();
  return { ok: afterEnter?.layers === (mode === "pen-commit" ? 1 : 0), detail: { delay, openPanes, afterEnter } };
});
await isolated("simplify", async () => {
  await blank(); await useUtility("pen");
  for (const point of [[0.35,0.43],[0.40,0.44],[0.45,0.43],[0.50,0.44],[0.55,0.43],[0.60,0.44],[0.65,0.43]]) await click(point);
  await key("Enter"); await requireState(s => s.layers === 1, "create path"); await sleep(1500);
  await useUtility("selectDirect"); await click([0.50,0.44]); await requireState(s => s.layers === 1 && s.selected === 1, "select only path");
  await openInspection();
  const nodeKey = '[data-ui-node-key="drawing-inspector.path.simplify"]';
  const field = page.locator(`input${nodeKey}, ${nodeKey} input`).first();
  await inspectorReady(field);
  const before = await canvasDigest();
  await field.fill("50"); await field.blur(); await sleep(2500);
  const simplified = await canvasDigest();
  await requireState(s => s.layers === 1 && s.selected === 1, "simplify keeps path");
  await key(`${MOD}+z`); await sleep(2500); const restored = await canvasDigest();
  return { ok: before !== simplified && before === restored, detail: { before, simplified, restored, state: await state() } };
});
await isolated("delete", async () => {
  await blank();
  await drawRect([0.30,0.40],[0.38,0.52]); await requireState(s => s.layers === 1, "first rectangle"); await sleep(1500);
  await drawRect([0.45,0.40],[0.53,0.52]); await requireState(s => s.layers === 2, "second rectangle"); await sleep(1500);
  await useUtility("selectMarquee"); await drag([0.27,0.37],[0.56,0.55],12);
  await requireState(s => s.layers === 2 && s.selected === 2, "select both rectangles");
  const form = await openCommandForm("deleteSelection"); await form.execute.click({ timeout: 15000 });
  const deleted = await requireState(s => s.layers === 0 && s.selected === 0, "delete both rectangles");
  await key(`${MOD}+z`); const undone = await requireState(s => s.layers === 2, "undo restores both rectangles");
  await key(`${MOD}+Shift+z`); const redone = await requireState(s => s.layers === 0, "redo deletes both rectangles");
  return { ok: true, detail: { deleted, undone, redone } };
});
await isolated("delete-keys", async () => {
  const cases = [];
  for (const token of ["Delete", "Backspace"]) {
    await blank();
    await drawRect([0.8, 0.72], [0.9, 0.82]);
    await requireState(s => s.layers === 1, "the rectangle was drawn");
    const selected = await waitState(s => s.selected === 1, 4000);
    if (!selected.ok) {
      await useUtility("selectMarquee");
      await drag([0.78, 0.7], [0.92, 0.84], 12);
    }
    const before = await requireState(s => s.layers === 1 && s.selected === 1, "selection before " + token);
    const composite = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"][tabindex]').first();
    await composite.focus({ timeout: 5000 });
    const target = await composite.evaluate(node => ({ active: document.activeElement === node, key: node.getAttribute("data-ui-node-key") }));
    if (!target.active) throw Error("The Drawing composite did not receive focus");
    await page.evaluate(key => {
      globalThis.drawDeletionKey = null;
      document.addEventListener("keydown", event => {
        if (event.key === key) setTimeout(() => {
          globalThis.drawDeletionKey = { trusted: event.isTrusted, handled: event.defaultPrevented };
        }, 0);
      }, { capture: true, once: true });
    }, token);
    const started = performance.now();
    await page.keyboard.press(token);
    const after = await requireState(s => s.layers === 0 && s.selected === 0, token + " deletes the selected rectangle");
    const key = await page.evaluate(() => globalThis.drawDeletionKey);
    if (!key?.trusted || !key.handled) throw Error("The trusted " + token + " was not handled");
    cases.push({ token, target, key, before, after, elapsedMs: Math.round(performance.now() - started) });
  }
  return { ok: true, detail: cases };
});
if (routeTrace) { report.routeTrace = routeEvidence; writeFileSync(join(out, "pen-route-trace.json"), JSON.stringify(routeEvidence, null, 2)); }
report.faults = faults;
writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
const failed = report.results.filter(result => !result.ok);
console.log(`DONE ${locale} pass=${report.results.length - failed.length} fail=${failed.length}`);
process.exit(failed.length ? 1 : 0);
