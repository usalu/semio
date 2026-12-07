/** 📷️ Exercises physical Viewer camera gestures and preserves the addressed page. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { planBrowserOutputPaths } from "./browser-output-paths.mjs";
import { linkedProxyColors } from "./browser-physical-interactions.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const { outDir } = planBrowserOutputPaths(ticket, process.env.SEMIO_PROBE_OUT ?? "layout-react-viewer-camera", ["report.json", "console.txt", "failure.png", "editor-before.png", "viewer-before.png", "viewer-panned.png", "viewer-zoomed.png", "editor-after.png"]);
mkdirSync(outDir, { recursive: true });
const target = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/");
target.searchParams.set("plugin", "layout"); target.searchParams.set("example", "linked-asset"); target.searchParams.set("role", "editor");
const report = { url: target.href, complete: false, checks: [] }, logs = [];
let browser, page, cancelled;
const save = () => { writeFileSync(join(outDir, "report.json"), JSON.stringify(report, null, 2)); writeFileSync(join(outDir, "console.txt"), logs.map(item => JSON.stringify(item)).join("\n")); };
const cancel = (reason, code) => { if (cancelled) return; cancelled = reason; report.failure = reason; save(); void browser?.close().catch(() => {}); process.exitCode = code; setTimeout(() => process.exit(code), 5000).unref(); };
const deadline = setTimeout(() => cancel("deadline", 124), 600000);
const interrupt = () => cancel("SIGINT", 130), terminate = () => cancel("SIGTERM", 143);
process.once("SIGINT", interrupt); process.once("SIGTERM", terminate);
const attr = (name, value) => `[${name}=${JSON.stringify(value)}]`;
async function one(locator, label) { await locator.first().waitFor({ state: "visible", timeout: 30000 }); assert.equal(await locator.count(), 1, `${label} uniqueness`); assert.ok(await locator.isEnabled(), `${label} enabled`); return locator; }
async function poll(label, observe, pass, ms = 90000) { const until = Date.now() + ms; let last; do { last = await observe(); if (pass(last)) return last; await page.waitForTimeout(300); } while (Date.now() < until); assert.fail(`${label}: ${JSON.stringify(last)}`); }
const tab = id => page.locator(`[data-slot="mode-dock-tab"]${attr("data-window-id", id)} [role="tab"]:visible`);
const canvas = id => page.locator(`${attr("data-surface-window-id", id)} canvas:not([aria-hidden="true"]):visible`);
const role = name => page.locator(`[id="playground.navbar.roles"] [data-role=${JSON.stringify(name)}]:visible`);
const segment = raw => { let out = "", upper = false; for (const ch of raw) { if ("-_. ".includes(ch)) { upper = true; continue; } if (!/[a-zA-Z0-9]/.test(ch)) continue; if (!out) out = ch.toLowerCase(); else if (upper) { out += ch.toUpperCase(); upper = false; } else out += ch; } return out; };
async function pageValue(windowId) {
  const key = windowId + "/page";
  const trigger = page.locator(`${attr("id", key)}[role="combobox"]:visible`);
  if (!await trigger.count()) await (await one(page.locator(`${attr("id", `framework.window.${segment(windowId)}.measures.unfold`)}:visible`), "Options unfold")).click();
  const value = await (await one(trigger, "Page option")).getAttribute("data-published-value");
  await (await one(page.locator(`${attr("id", `framework.window.${segment(windowId)}.measures.fold`)}:visible`), "Options fold")).click();
  return value;
}
function colorBounds(paint, color) {
  const { width, height, channels } = paint.info;
  let left = width, top = height, right = -1, bottom = -1, count = 0;
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * channels;
    if (color.every((v, i) => Math.abs(v - paint.data[at + i]) <= 16)) { left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y); count++; }
  }
  return { count, x: left - width / 2, y: top - height / 2, width: right - left + 1, height: bottom - top + 1 };
}
try {
  const fixture = readFileSync(join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🔗️linked-asset/🗣️.dsl.semio"), "utf8");
  const encoded = fixture.match(/proxy-data-url="data:image\/png;base64,([^"]+)"/)?.[1]; assert.ok(encoded);
  const colors = await linkedProxyColors(Buffer.from(encoded, "base64"));
  const blue = colors.find(color => color[2] > color[0] + 48); assert.ok(blue, "authored blue chart color");
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(root).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ channel: "chromium", headless: true });
  page = await (await browser.newContext({ viewport: { width: 2400, height: 1800 }, deviceScaleFactor: 1, locale: "en-US" })).newPage();
  page.setDefaultTimeout(15000);
  page.on("console", message => logs.push({ type: message.type(), text: message.text() })); page.on("pageerror", error => logs.push({ type: "pageerror", text: String(error) }));
  await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout" || !!document.documentElement.getAttribute("data-semio-os-error"), null, { timeout: 180000 });
  assert.equal(await page.locator("html").getAttribute("data-semio-os-error"), null);
  const observe = async (windowId, filename) => { const bytes = await (await one(canvas(windowId), "Canvas")).screenshot(); if (filename) writeFileSync(join(outDir, filename), bytes); return colorBounds(await sharp(bytes).removeAlpha().raw().toBuffer({ resolveWithObject: true }), blue); };
  const present = bounds => bounds.count >= 16 && bounds.width >= 4 && bounds.height >= 4;
  await (await one(tab("layout-preview"), "Editor Preview tab")).click();
  const editorPage = await pageValue("layout-preview"); assert.equal(editorPage, "page-1");
  const editorBefore = await poll("Editor linked chart", () => observe("layout-preview"), present); await observe("layout-preview", "editor-before.png");
  await (await one(role("viewer"), "Viewer role")).click();
  await page.waitForFunction(() => [...document.querySelectorAll('[data-role="viewer"][data-app-id]')].some(e => e.getAttribute("data-app-id") === "s.layout.layout@1/*#viewer" && e.getClientRects().length), null, { timeout: 90000 });
  const viewerId = "layout-view-preview";
  const viewerPage = await pageValue(viewerId); assert.equal(viewerPage, "page-1");
  const before = await poll("Viewer linked chart", () => observe(viewerId), present); await observe(viewerId, "viewer-before.png");
  const viewerCanvas = await one(canvas(viewerId), "Viewer canvas");
  const box = await viewerCanvas.boundingBox(); assert.ok(box);
  const start = [box.x + box.width * 0.4, box.y + box.height * 0.4];
  await page.mouse.move(...start); await page.mouse.down({ button: "middle" }); await page.mouse.move(start[0] + 70, start[1] + 45, { steps: 8 }); await page.mouse.up({ button: "middle" });
  const panned = await poll("Viewer pan moves chart by the physical drag", () => observe(viewerId), b => present(b) && Math.abs((b.x - before.x) - 70) <= 8 && Math.abs((b.y - before.y) - 45) <= 8 && Math.abs(b.width - before.width) <= 4 && Math.abs(b.height - before.height) <= 4);
  await observe(viewerId, "viewer-panned.png"); assert.equal(await pageValue(viewerId), viewerPage);
  await poll("Viewer pan survives Page options refresh", () => observe(viewerId), b => present(b) && Math.abs(b.x - panned.x) <= 4 && Math.abs(b.y - panned.y) <= 4);
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, -180);
  const zoomed = await poll("Viewer wheel enlarges chart", () => observe(viewerId), b => present(b) && b.width >= panned.width * 1.08 && b.height >= panned.height * 1.08);
  await observe(viewerId, "viewer-zoomed.png"); assert.equal(await pageValue(viewerId), viewerPage);
  await poll("Viewer zoom survives Page options refresh", () => observe(viewerId), b => present(b) && Math.abs(b.width - zoomed.width) <= 4 && Math.abs(b.height - zoomed.height) <= 4);
  report.checks.push({ name: "viewer-pan-and-zoom", page: viewerPage, blue, before, panned, zoomed }); save();
  await (await one(role("editor"), "Editor role")).click(); await (await one(tab("layout-preview"), "returned Editor Preview")).click();
  const editorPageAfter = await pageValue("layout-preview"); assert.equal(editorPageAfter, editorPage);
  const close = (a, b) => ["x", "y", "width", "height"].every(key => Math.abs(a[key] - b[key]) <= 4);
  const editorAfter = await poll("Editor Preview camera remains at its baseline", () => observe("layout-preview"), b => present(b) && close(b, editorBefore)); await observe("layout-preview", "editor-after.png");
  report.checks.push({ name: "editor-camera-isolation", page: editorPageAfter, before: editorBefore, after: editorAfter });
  const faults = logs.filter(item => (item.type === "error" || item.type === "pageerror" || /trapped|panicked|action failed|shell fault|unreachable/i.test(item.text)) && !item.text.includes("contributions push refused empty pack")); assert.deepEqual(faults, [], "browser faults");
  report.complete = true;
} catch (error) { if (!cancelled) { report.failure = String(error?.stack ?? error); process.exitCode = 1; if (page) await page.screenshot({ path: join(outDir, "failure.png") }).catch(() => {}); } console.error(report.failure); }
finally { clearTimeout(deadline); process.off("SIGINT", interrupt); process.off("SIGTERM", terminate); await browser?.close().catch(() => {}); save(); }
