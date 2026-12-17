/** 🔬 Measures canvas presentation of an identified 768-shape edit and Undo. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { performance } from "node:perf_hooks";

const base = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(base, "🟦️.mjs"));
const { repoCacheDirectory } = require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const { chromium } = require("playwright");
const { createCanvas, loadImage } = require("@napi-rs/canvas");
const { editWorkload } = await import(pathToFileURL(join(base, "🕹️edit-fixture.mjs")));
const { openCommandRow } = await import(pathToFileURL(join(base, "🎛️commands.mjs")));
const { uploadSvgAndWaitForTree } = await import(pathToFileURL(join(base, "🌳️imported-svg.mjs")));
const fixture = JSON.parse(readFileSync(join(base, "🕹️edit.json"), "utf8"));
const journey = JSON.parse(readFileSync(join(base, "🔣️.json"), "utf8"));
assert(process.argv[2] && process.argv[3], "Usage: <url> <ticket-generated-output-directory>");
const url = new URL(process.argv[2]), out = resolve(process.argv[3]);
url.searchParams.set("plugin", "draw"); url.searchParams.set("lang", "en");
mkdirSync(out, { recursive: true });
const expected = "b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a";
const receiptUrl = new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"), url.origin);
const receipt = async () => { const r = await fetch(receiptUrl); assert(r.ok, "receipt HTTP failure"); return (await r.json()).wasmSha256; };
const report = { url: url.href, outcome: "incomplete", errors: [] };
const save = () => writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
report.receiptBefore = await receipt(); assert.equal(report.receiptBefore, expected); save();
let browser;
try {
  browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
  const page = await browser.newPage({ locale: "en", viewport: { width: 1600, height: 1000 } });
  page.on("pageerror", e => report.errors.push(String(e)));
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), journey.ready);
  const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const canvas = surface.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const showStatus = async () => { if (!await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click(); await status.waitFor({ state: "visible" }); };
  const waitSelected = async selected => { await showStatus(); await page.waitForFunction(n => { const t = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? ""; const m = t.match(/(\d+) layers? · (\d+) selected/); return !!m && Number(m[1]) === 1 && Number(m[2]) === n; }, selected, { timeout: 120000 }); };
  const workload = editWorkload({ columns: 32, rows: 24 }, fixture.spacing);
  const marker = workload.svg.replace('width="18" height="18" fill="#0c4aa4"', 'width="9" height="18" fill="#ef5c17"');
  assert.notEqual(marker, workload.svg);
  const row = await openCommandRow(page, { ...journey.exportCommand, command: "importSvg" });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), row.click({ timeout: 15000 })]);
  const { child } = await uploadSvgAndWaitForTree(page, chooser, { name: "edit-768-marker.svg", mimeType: "image/svg+xml", buffer: Buffer.from(marker) }, 768, observation => { report.import = observation; save(); });
  await waitSelected(0);
  report.selectedId = await child.getAttribute("id");
  assert.equal(report.selectedId, "panel:framework.panel.artifact/svg.0");
  await child.click({ timeout: 15000 }); await waitSelected(1);
  if (await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
  await surface.focus();
  const frame = async () => {
    const png = await canvas.screenshot({ timeout: 15000 }), image = await loadImage(png), box = await canvas.boundingBox(), dpr = await page.evaluate(() => devicePixelRatio);
    assert(box && Math.abs(image.width - box.width * dpr) < 2 && Math.abs(image.height - box.height * dpr) < 2, "canvas clipped");
    const c = createCanvas(image.width, image.height), ctx = c.getContext("2d"); ctx.drawImage(image, 0, 0);
    const pixels = ctx.getImageData(0, 0, image.width, image.height).data, mask = new Uint8Array(image.width * image.height);
    for (let i = 0; i < mask.length; i++) { const k = i * 4; if (Math.abs(pixels[k] - 239) <= 16 && Math.abs(pixels[k + 1] - 92) <= 16 && Math.abs(pixels[k + 2] - 23) <= 16 && pixels[k + 3] >= 240) mask[i] = 1; }
    const seen = new Uint8Array(mask.length); let best = [];
    for (let i = 0; i < mask.length; i++) if (mask[i] && !seen[i]) {
      const component = [i]; seen[i] = 1;
      for (let j = 0; j < component.length; j++) { const p = component[j], x = p % image.width, y = Math.floor(p / image.width); for (const q of [x ? p - 1 : -1, x + 1 < image.width ? p + 1 : -1, y ? p - image.width : -1, y + 1 < image.height ? p + image.width : -1]) if (q >= 0 && mask[q] && !seen[q]) { seen[q] = 1; component.push(q); } }
      if (component.length > best.length) best = component;
    }
    assert(best.length >= 16, "orange marker must have a sizeable contiguous visible fill");
    let minX = image.width, minY = image.height, maxX = 0, maxY = 0;
    for (const p of best) { const x = p % image.width, y = Math.floor(p / image.width); minX = Math.min(minX, x); maxX = Math.max(maxX, x); minY = Math.min(minY, y); maxY = Math.max(maxY, y); }
    return { png, mask: Buffer.from(mask), width: image.width, height: image.height, mass: best.length, bbox: { minX, minY, maxX, maxY } };
  };
  const same = (a, b) => a.width === b.width && a.height === b.height && a.mask.equals(b.mask);
  const stable = async (predicate, timeout = 30000) => { const started = performance.now(); let previous; while (performance.now() - started < timeout) { const current = await frame(); if (predicate(current) && previous && same(previous, current)) return { frame: current, elapsedMs: Math.round(performance.now() - started) }; previous = current; await page.waitForTimeout(100); } throw Error("stable expected marker frame not observed"); };
  const baseline = (await stable(() => true)).frame;
  writeFileSync(join(out, "before.png"), baseline.png);
  report.baseline = { bbox: baseline.bbox, mass: baseline.mass, width: baseline.width, height: baseline.height }; save();
  const beginTrace = () => page.evaluate(() => performance.now());
  const trace = start => page.evaluate(start => {
    const phases = {};
    for (const entry of performance.getEntriesByType("measure")) {
      if (!entry.name.startsWith("semio.") || entry.startTime < start) continue;
      const phase = phases[entry.name] ??= { count: 0, firstMs: Math.round(entry.startTime - start), lastMs: 0, longestMs: 0 };
      phase.count++;
      phase.lastMs = Math.max(phase.lastMs, Math.round(entry.startTime - start + entry.duration));
      phase.longestMs = Math.max(phase.longestMs, Math.round(entry.duration));
    }
    return phases;
  }, start);
  const nudgeClock = await beginTrace();
  const nudgeStart = performance.now(); await page.keyboard.press("Shift+ArrowRight");
  const moved = await stable(f => f.bbox.minX > baseline.bbox.minX && f.bbox.maxX > baseline.bbox.maxX && f.bbox.minY === baseline.bbox.minY && f.bbox.maxY === baseline.bbox.maxY && Math.abs(f.mass - baseline.mass) <= Math.max(4, baseline.mass * 0.2));
  report.nudgePresentUpperBoundMs = Math.round(performance.now() - nudgeStart);
  report.nudgePhases = await trace(nudgeClock);
  report.moved = { bbox: moved.frame.bbox, mass: moved.frame.mass };
  writeFileSync(join(out, "moved.png"), moved.frame.png); save();
  const observeHistory = () => page.evaluate(() => Array.from(document.querySelectorAll("[data-history-json]"), node => node.getAttribute("data-history-json")).map(row => row?.slice(0, 360)));
  report.historyBeforeUndo = await observeHistory();
  const undoClock = await beginTrace();
  const undoStart = performance.now(); await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+z`);
  const restoredPlacement = f => f.width === baseline.width && f.height === baseline.height && Object.keys(baseline.bbox).every(edge => f.bbox[edge] === baseline.bbox[edge]) && Math.abs(f.mass - baseline.mass) <= baseline.mass * 0.05;
  const undone = await stable(restoredPlacement, 12000).catch(async error => {
    const last = await frame();
    writeFileSync(join(out, "undo-last.png"), last.png);
    report.lastUndoFrame = { bbox: last.bbox, mass: last.mass, history: await observeHistory() };
    throw error;
  });
  report.undoPresentUpperBoundMs = Math.round(performance.now() - undoStart);
  report.undoPhases = await trace(undoClock);
  report.restored = { bbox: undone.frame.bbox, mass: undone.frame.mass, exactMask: same(undone.frame, baseline), history: await observeHistory() };
  writeFileSync(join(out, "undo.png"), undone.frame.png);
  assert.deepEqual(report.errors, []);
  report.outcome = "passed";
} catch (error) {
  report.errors.push(String(error?.stack ?? error));
  report.outcome = "failed";
} finally {
  try { report.receiptAfter = await receipt(); assert.equal(report.receiptAfter, expected); } catch (error) { report.errors.push(String(error)); report.outcome = "failed"; }
  if (browser) await browser.close();
  save();
}
if (report.outcome !== "passed") process.exitCode = 1;
