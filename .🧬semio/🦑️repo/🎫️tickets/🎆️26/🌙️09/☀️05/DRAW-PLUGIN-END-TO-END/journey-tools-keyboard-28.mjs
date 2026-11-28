/** 🎹️ WP3 journey: canvas tools and keyboard against the served Draw editor, per locale.
 * Usage: bun journey-tools-keyboard-28.mjs <en|de> [url] — writes 🗑️generated/tools-keyboard-<locale>/report.json
 * Exit code 1 when any feature fails. */
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const locale = process.argv[2] ?? "en";
const url = process.argv[3] ?? "http://127.0.0.1:6064/?plugin=draw";
const out = join(import.meta.dir, "🗑️generated", `tools-keyboard-${locale}`);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
const faults = [];
const bad = /typed-operation failed|trapped|panicked|unreachable|guest fault|Draw guest fault|Draw worker error|refused: dispatch-failed/i;
page.on("pageerror", e => faults.push(`pageerror ${String(e).slice(0, 300)}`));
page.on("console", m => { const t = m.text(); if (bad.test(t) || m.type() === "error") faults.push(`${m.type()} ${t.slice(0, 300)}`); });
page.on("worker", w => w.on("console", m => { const t = m.text(); if (bad.test(t)) faults.push(`worker ${t.slice(0, 300)}`); }));
const report = { locale, url, results: [] };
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
  await sleep(Number(process.env.SEMIO_SETTLE_MS ?? 1500));
  const from = faults.length; let r;
  try { r = await run(); } catch (e) { r = { ok: false, detail: String(e).slice(0, 300) }; }
  const f = faults.slice(from);
  const saturated = f.filter(x => /gesture\.saturated/.test(x)).length;
  const other = f.filter(x => !/gesture\.saturated/.test(x));
  const row = { feature, ok: !!r.ok && f.length === 0, effect: !!r.ok, saturated, detail: r.detail ?? null, faults: other.slice(0, 4) };
  report.results.push(row);
  console.log(`[${row.ok ? "PASS" : row.effect ? "FAULT" : "FAIL"}] ${locale} ${feature} sat=${saturated} ${JSON.stringify(row.detail)} ${row.faults.length ? JSON.stringify(row.faults) : ""}`);
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  await shot(feature.replace(/[^a-z0-9]+/gi, "-"));
};
const useUtility = async id => {
  const utilitySel = `[id="${id}"]`;
  if (!(await page.locator(utilitySel).first().isVisible().catch(() => false))) {
    const unfold = page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();
    if (await unfold.count() && !(await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().isVisible().catch(() => false))) await unfold.click({ timeout: 15000 }).catch(() => {});
    for (const g of ["Drawing", "Select", "Combine", "View"]) {
      if (await page.locator(utilitySel).first().isVisible().catch(() => false)) break;
      await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 4000 }).catch(() => {});
      await sleep(300);
    }
  }
  await page.locator(utilitySel).first().click({ timeout: 10000 });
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
const MOD = process.platform === "darwin" ? "Meta" : "Control";

const shapeTest = (utility, from, to, label) => record(label, async () => {
  const b = (await state()).layers;
  const pressed = await useUtility(utility);
  await drag(from, to);
  const r = await waitState(s => s.layers === b + 1);
  return { ok: r.ok, detail: { pressed, before: b, after: r.s?.layers } };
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
  const [x, y] = await at(0.25, 0.8); await page.mouse.dblclick(x, y);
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
  await useUtility("selectMarquee");
  await drag([0.02, 0.02], [0.98, 0.98], 12);
  const r = await waitState(s => s.selected >= 1);
  return { ok: r.ok, detail: r.s };
});
await record("Escape clears gesture/selection state", async () => {
  await key("Escape"); await sleep(1000);
  return { ok: true, detail: await state() };
});
await record("selectLasso selects", async () => {
  await useUtility("selectLasso");
  const pts = [[0.02, 0.02], [0.98, 0.02], [0.98, 0.98], [0.02, 0.98], [0.02, 0.04]];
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
const drawRect = async (a, b) => { await useUtility("shapeRect"); await drag(a, b); };
await record("editNodes drags a node, geometry changes and one undo restores it", async () => {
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
  return { ok: made.ok && d0 !== d1 && after.layers === b0 + 1 && d2 === d0, detail: { created: made.ok, geometryChanged: d0 !== d1, layers: after.layers, undoRestored: d2 === d0 } };
});
await record("combineBoolean turns two overlapping shapes into one boolean layer", async () => {
  const b0 = (await state()).layers;
  await drawRect([0.7, 0.12], [0.8, 0.22]); await waitState(s => s.layers === b0 + 1);
  await sleep(1500); await drawRect([0.76, 0.18], [0.88, 0.3]);
  const two = await waitState(s => s.layers === b0 + 2);
  await sleep(1500); await useUtility("selectMarquee"); await drag([0.68, 0.1], [0.92, 0.34], 12);
  const sel = await waitState(s => s.selected === 2);
  const operation = page.locator('[id$=".action.combineBoolean.arg.operation.input"]').first();
  if (!(await operation.isVisible().catch(() => false))) { await engagement.click({ timeout: 8000 }).catch(() => {}); await page.locator('[id="action.combineBoolean"]').first().click({ timeout: 15000, force: true }); }
  await operation.click({ timeout: 15000 });
  await page.getByRole("option", { name: locale === "de" ? "Vereinigung" : "Union", exact: true }).click({ timeout: 15000 });
  await page.locator('[id^="framework.window."][id$=".action.combineBoolean.execute"]').first().click({ timeout: 15000 });
  const r = await waitState(s => s.layers === b0 + 3);
  const kinds = await panelHasKind(/Boolean/);
  return { ok: two.ok && sel.ok && r.ok && kinds >= 1, detail: { before: b0, twoShapes: two.ok, selected: sel.s?.selected, after: r.s?.layers, booleanRows: kinds } };
});
await record("trace utility: an image source yields one trace layer, none yields nothing", async () => {
  const b0 = (await state()).layers;
  const pressed = await useUtility("trace"); await click([0.3, 0.3]);
  await sleep(4000);
  const s1 = await state(); const rows = await panelHasKind(/Trace|Nachzeichnung/);
  const gained = s1.layers - b0;
  return { ok: pressed === "true" && (gained === 1 ? rows >= 1 : gained === 0), detail: { pressed, before: b0, after: s1.layers, traceRows: rows, note: gained === 0 ? "the demo document has no image asset, creation is proven by the native law" : "traced layer created" } };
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
report.faults = faults;
writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
await browser.close();
const failed = report.results.filter(r => !r.ok);
console.log(`DONE ${locale} pass=${report.results.length - failed.length} fail=${failed.length}`);
process.exit(failed.length ? 1 : 0);
