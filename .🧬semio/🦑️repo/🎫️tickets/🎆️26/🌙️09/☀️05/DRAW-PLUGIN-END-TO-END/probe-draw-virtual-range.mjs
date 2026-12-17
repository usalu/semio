/** 🌳️ Trusted range selection across an unmounted Draw Layers viewport. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const tests = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(tests, "🟦️.mjs"));
const { repoCacheDirectory } = require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const { chromium } = require("playwright");
const { default: Ajv } = await import("ajv");
const fixture = JSON.parse(readFileSync(join(here, "draw-virtual-range-law.json"), "utf8"));
const validate = new Ajv().compile({ type: "object", required: ["columns", "rows", "logicalChildren", "firstOrdinal", "lastOrdinal", "expectedSelected"], additionalProperties: false, properties: Object.fromEntries(["columns", "rows", "logicalChildren", "firstOrdinal", "lastOrdinal", "expectedSelected"].map(key => [key, { type: "integer", minimum: 1 }])) });
assert(validate(fixture), JSON.stringify(validate.errors));
assert.equal(fixture.columns * fixture.rows, fixture.logicalChildren);
assert.equal(fixture.expectedSelected, fixture.lastOrdinal - fixture.firstOrdinal + 1);
const [{ openCommandRow }, { waitImportedSvgTree }] = await Promise.all(["🎛️commands.mjs", "🌳️imported-svg.mjs"].map(name => import(pathToFileURL(join(tests, name)).href)));
const journey = JSON.parse(readFileSync(join(tests, "🔣️.json"), "utf8"));
const [origin, locale, attempt, expectedComponent, shape = "flat"] = process.argv.slice(2);
assert(origin && journey.locales.includes(locale) && /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(attempt ?? "") && /^[a-f0-9]{64}$/.test(expectedComponent ?? ""));
assert(["flat", "collapsed"].includes(shape));
const url = new URL(origin); url.searchParams.set("plugin", "draw");
const output = join(here, "🗑️generated", "performance-dec10", `virtual-range-${attempt}-${locale}`); mkdirSync(output, { recursive: false });
const report = { url: url.href, locale, expectedComponent, fixture, shape, events: [], errors: [] };
const save = () => writeFileSync(join(output, "report.json"), JSON.stringify(report, null, 2));
const receiptUrl = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const receipt = async () => { const response = await fetch(receiptUrl, { cache: "no-store", signal: AbortSignal.timeout(5000) }); assert(response.ok); const body = await response.json(); assert.equal(body.wasmSha256, expectedComponent); assert.equal(body.pluginId, "draw"); assert.equal(body.profile, "prototype"); return body.wasmSha256; };
const rectangles = Array.from({ length: fixture.logicalChildren }, (_, index) => `<rect id="range-${index}" x="${(index % fixture.columns) * 24 + 3}" y="${Math.floor(index / fixture.columns) * 24 + 3}" width="18" height="18" fill="#0c4aa4"/>`);
if (shape === "collapsed") rectangles[1] = `<g id="range-closed">${rectangles[1]}<rect x="27" y="12" width="6" height="6" fill="#ff2104"/></g>`;
const shapes = rectangles.join("");
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${fixture.columns * 24}" height="${fixture.rows * 24}" viewBox="0 0 ${fixture.columns * 24} ${fixture.rows * 24}">${shapes}</svg>`;
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
let page;
try {
  report.beforeReceipt = await receipt();
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } }); page = await context.newPage();
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  page.on("pageerror", error => report.errors.push(String(error)));
  page.on("console", message => { if (/retained surface render fault|guest fault|worker rejection|refused: dispatch-failed/i.test(message.text())) report.errors.push(message.text()); });
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), journey.ready);
  const command = await openCommandRow(page, { ...journey.exportCommand, command: "importSvg" });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), command.click({ timeout: 15000 })]);
  await chooser.setFiles({ name: "range-192.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) });
  await waitImportedSvgTree(page, fixture.logicalChildren, 60000);
  const tree = page.locator('[data-tree-window-key="svg"]').first();
  const row = ordinal => tree.locator(`[role="treeitem"][aria-level="2"][aria-posinset="${ordinal}"][aria-setsize="${fixture.logicalChildren}"]`).first();
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  if (!await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click({ timeout: 15000 });
  await status.waitFor({ state: "visible", timeout: 15000 });
  const selected = async () => { const text = await status.innerText(); const match = text.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/); return { text, count: match ? Number(match[2]) : null }; };
  const expectSelected = async expected => { await page.waitForFunction(expected => { const text = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? ""; const match = text.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/); return !!match && Number(match[2]) === expected; }, expected, { timeout: 20000 }); return selected(); };
  await row(fixture.firstOrdinal).waitFor({ state: "visible", timeout: 15000 });
  if (shape === "collapsed") {
    const group = row(fixture.firstOrdinal + 1);
    assert.match(await group.getAttribute("aria-expanded") ?? "", /^(?:true|false)$/);
    if (await group.getAttribute("aria-expanded") === "true") {
      await group.press("ArrowLeft");
      await page.waitForFunction(id => document.getElementById(id)?.getAttribute("aria-expanded") === "false", await group.getAttribute("id"), { timeout: 8000 });
    }
    assert.equal(await tree.locator('[role="treeitem"][aria-level="3"]').count(), 0);
    report.events.push({ phase: "collapsed", groupOpen: await group.getAttribute("aria-expanded"), mountedChildren: 0 });
  }
  await row(fixture.firstOrdinal).click({ timeout: 15000 }); report.events.push({ phase: "anchor", ...(await expectSelected(1)) });
  const offset = await tree.evaluate(element => { for (let parent = element.parentElement; parent; parent = parent.parentElement) { if (parent.scrollHeight - parent.clientHeight < 2 || !/^(auto|scroll|overlay)$/.test(getComputedStyle(parent).overflowY)) continue; parent.scrollTop = parent.scrollHeight; return parent.scrollTop; } throw Error("Layers tree has no scrollable viewport"); });
  assert(offset > 0); await row(fixture.lastOrdinal).waitFor({ state: "visible", timeout: 20000 });
  assert.equal(await row(fixture.firstOrdinal).count(), 0, "the anchor must leave the served window");
  assert((await tree.locator('[role="treeitem"][aria-level="2"]').count()) < fixture.logicalChildren, "the range must exceed the served window");
  report.events.push({ phase: "scrolled", offset, firstMounted: await row(fixture.firstOrdinal).count(), lastOrdinal: fixture.lastOrdinal });
  const started = performance.now();
  await row(fixture.lastOrdinal).click({ modifiers: ["Shift"], timeout: 15000 });
  try { report.events.push({ phase: "range", elapsedMs: Math.round(performance.now() - started), ...(await expectSelected(fixture.expectedSelected)) }); }
  catch (error) { report.events.push({ phase: "range-timeout", ...(await selected()) }); throw error; }
  report.afterReceipt = await receipt(); assert.deepEqual(report.errors, []); report.passed = true;
} catch (error) {
  report.failure = String(error); if (page) { report.afterReceipt = await receipt().catch(error => String(error)); await page.screenshot({ path: join(output, "failure.png") }).catch(() => undefined); } process.exitCode = 1;
} finally { save(); await browser.close(); }
console.log(JSON.stringify({ passed: report.passed === true, report: join(output, "report.json"), failure: report.failure }));
