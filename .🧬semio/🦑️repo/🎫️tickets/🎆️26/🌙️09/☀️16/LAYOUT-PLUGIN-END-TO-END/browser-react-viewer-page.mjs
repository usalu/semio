/** 👁️ Verifies the real Layout Viewer page option and its read-only surface. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { countChangedCanvasPixels, validateCanvasCapture } from "./media-oracles.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-viewer-page", ["report.json", "console.txt", "failure.png", "baseline.png", "alternate.png", "restored.png"]);
mkdirSync(outDir, { recursive: true });
const url = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
url.searchParams.set("plugin", "layout"); url.searchParams.set("example", "demo");
const report = { url: url.href, complete: false, steps: [] }, logs = [], started = Date.now();
let browser, page, cancelled;
const save = () => { writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2)); writeFileSync(join(outDir, "console.txt"), logs.map(x => JSON.stringify(x)).join("\n")); };
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const timeout = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130), terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const id = value => `[id=${JSON.stringify(value)}]`;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true });
  const context = await browser.newContext({ viewport: { width: 1900, height: 1200 }, locale: "en-US" });
  page = await context.newPage(); page.setDefaultTimeout(15000);
  page.on("console", message => logs.push({ type: message.type(), text: message.text() }));
  page.on("pageerror", error => logs.push({ type: "pageerror", text: String(error) }));
  const one = async (locator, label) => { await locator.first().waitFor({ state: "visible" }); assert.equal(await locator.count(), 1, `${label} uniqueness`); assert.ok(await locator.isEnabled(), `${label} enabled`); return locator; };
  const step = (name, detail) => { const faults = logs.filter(x => (x.type === "error" || x.type === "pageerror" || /trapped|panicked|action failed|shell fault|unreachable/i.test(x.text)) && !x.text.includes("contributions push refused empty pack")); assert.deepEqual(faults, [], `${name} console faults`); report.steps.push({ name, detail, ms: Date.now() - started }); save(); };
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" || !!document.documentElement.getAttribute("data-semio-os-error"), undefined, { timeout: 240000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const viewer = page.locator('[id="playground.navbar.roles"] [data-role="viewer"]:visible');
  await (await one(viewer, "Viewer role")).click();
  await page.waitForFunction(() => [...document.querySelectorAll('[data-role="viewer"][data-app-id]')].some(e => e.getAttribute("data-app-id") === "s.layout.layout@1/*#viewer" && e.getClientRects().length), undefined, { timeout: 90000 });
  const active = page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-view-preview"][data-active="true"]:visible');
  await one(active, "Viewer Preview tab");
  assert.equal(await page.locator('[data-slot="mode-dock-tab"][data-window-id="layout-blueprint"]:visible').count(), 0, "Viewer has no Blueprint editor");
  const canvas = page.locator('[data-surface-id="window:layout-view-preview"] canvas:not([aria-hidden="true"]):visible');
  await one(canvas, "Viewer Preview canvas");
  const captureCanvas = async () => {
    const png = await canvas.evaluate(element => element.toDataURL("image/png"));
    const prefix = "data:image/png;base64,";
    assert.ok(png.startsWith(prefix), "Viewer canvas exposes rendered PNG pixels");
    return Buffer.from(png.slice(prefix.length), "base64");
  };
  const trigger = page.locator(`${id("layout-view-preview/page")}[role="combobox"]:visible`);
  if (!await trigger.count()) await (await one(page.locator(`${id("framework.window.layoutViewPreview.measures.unfold")}:visible`), "Viewer Window Options")).click();
  await one(trigger, "Viewer Page option");
  const baseline = await trigger.getAttribute("data-published-value");
  assert.ok(["page-1", "page-2"].includes(baseline), "published demo page");
  const select = async value => { await (await one(trigger, "Viewer Page option")).click(); const controls = await trigger.getAttribute("aria-controls"); assert.ok(controls); await (await one(page.locator(`${id(controls)} [role="option"][data-value=${JSON.stringify(value)}]:visible`), value)).click(); await page.waitForFunction(([key, target]) => document.getElementById(key)?.getAttribute("data-published-value") === target, ["layout-view-preview/page", value], { timeout: 60000 }); };
  const before = await captureCanvas(); await validateCanvasCapture(before); writeFileSync(join(outDir, "baseline.png"), before);
  step("viewer-boot", { app: "s.layout.layout@1/*#viewer", surface: "window:layout-view-preview", page: baseline });
  const other = baseline === "page-1" ? "page-2" : "page-1";
  await select(other);
  let after, changed = 0; const until = Date.now() + 60000;
  while (Date.now() < until) { after = await captureCanvas(); changed = await countChangedCanvasPixels(before, after); if (changed >= 20) break; await page.waitForTimeout(300); }
  assert.ok(changed >= 20, `Preview paint must change for other demo page: ${changed}`);
  await validateCanvasCapture(after); writeFileSync(join(outDir, "alternate.png"), after);
  step("page-change", { before: baseline, after: other, changedPixels: changed });
  await select(baseline);
  let restored, residual = Infinity; const restoreUntil = Date.now() + 60000;
  while (Date.now() < restoreUntil) { restored = await captureCanvas(); residual = await countChangedCanvasPixels(before, restored); if (residual <= 20) break; await page.waitForTimeout(300); }
  if (restored) writeFileSync(join(outDir, "restored.png"), restored);
  assert.ok(residual <= 20, `baseline paint must return: ${residual}`);
  await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
  const search = page.locator('[role="dialog"] [data-slot="command-input"]:visible'); await (await one(search, "command search")).fill("Add Frame");
  assert.equal(await page.locator('[role="dialog"] [data-command-item-id$="#editor.addFrame"]:visible').count(), 0, "Viewer offers no editor Add Frame command");
  await page.keyboard.press("Escape");
  step("restore-and-read-only", { restored: baseline, residualPixels: residual, editorAddFrameOffered: false });
  report.complete = true; save();
} catch (error) { report.failure = String(error?.stack ?? error); if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); save(); console.error(report.failure); process.exitCode = 1; }
finally { clearTimeout(timeout); process.off("SIGINT", interrupt); process.off("SIGTERM", terminate); await browser?.close().catch(() => {}); }
