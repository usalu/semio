/** 🎯️ Correlates camera input provenance, direct actor result and document-load gate against a pinned browser. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { instrumentCameraModule } from "./camera-origin-instrumentation.mjs";
const [origin, pinned, output] = process.argv.slice(2);
assert(origin && /^[0-9a-f]{64}$/.test(pinned ?? "") && output, "Expected root origin, exact component SHA and fresh output directory");
const base = new URL(origin); assert(base.pathname === "/" && !base.search && !base.hash, "Expected root origin");
const dir = resolve(output); assert(join(dir, "before.png").length <= 256, "Output path too long"); await mkdir(dir);
const receiptUrl = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), base);
const receipt = async () => { const response = await fetch(receiptUrl, { cache: "no-store", signal: AbortSignal.timeout(15000) }); assert(response.ok); const value = await response.json(); assert.equal(value.wasmSha256, pinned); return { wasmSha256: value.wasmSha256, semanticDescriptorSha256: value.semanticDescriptorSha256 }; };
const report = { origin: base.href, pinned, status: "running", warnings: [], errors: [], snapshots: [] };
const save = () => writeFile(join(dir, "report.json"), JSON.stringify(report, null, 2) + "\n");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
let browser, page;
try {
  report.beforeReceipt = await receipt();
  browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
  const context = await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 }, serviceWorkers: "block" });
  await context.addInitScript(() => {
    const records = globalThis.__cameraRecords = { total: 0, first: [], last: [] };
    globalThis.__cameraProbe = (kind, data) => {
      let json; try { json = JSON.stringify(data, (_key, value) => typeof value === "bigint" ? value.toString() : value); } catch (error) { json = JSON.stringify({ serializationError: String(error) }); }
      if (!/^(load-|marker|instrumentation)/.test(kind) && !/setCamera|setActiveExample|cancelled/i.test(json)) return;
      const row = { at: new Date().toISOString(), monotonicMs: performance.now(), kind, data: json.length <= 8192 ? JSON.parse(json) : { truncatedJson: json.slice(0, 8192), length: json.length } };
      records.total++; if (records.first.length < 100) records.first.push(row); records.last.push(row); if (records.last.length > 400) records.last.shift();
    };
  });
  page = await context.newPage();
  await page.routeWebSocket(address => address.host === base.host && address.searchParams.has("token"), () => undefined);
  await page.route("**/*", async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    if (!path.endsWith("🟦️.ts") || !/shell-actions|document-load-gate/.test(path)) return route.continue();
    const response = await route.fetch(); const { source, markers } = instrumentCameraModule(path, await response.text());
    if (!markers.length) return route.fulfill({ response });
    await route.fulfill({ response, body: `globalThis.__cameraProbe?.("instrumentation", ${JSON.stringify({ path, markers })});\n${source}` });
  });
  page.on("pageerror", error => { if (report.errors.length < 100) report.errors.push(error.stack ?? String(error)); });
  page.on("worker", worker => worker.on("console", message => { if (message.type() === "error" && report.errors.length < 100) report.errors.push(`worker ${message.text().slice(0, 2000)}`); }));
  page.on("console", message => { const text = message.text(); if ((message.type() === "warning" || message.type() === "error") && report.warnings.length < 100) report.warnings.push({ at: new Date().toISOString(), type: message.type(), text: text.slice(0, 2000) }); });
  await page.goto(new URL("?plugin=draw&lang=en", base).href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await page.locator("[id=\"playground.navbar.fixture\"]").getByText("Demo", { exact: true }).waitFor({ timeout: 90000 });
  const toggle = page.locator("[id^=\"framework.window.\"][id$=\".engagement.toggle\"]").first();
  const status = page.locator("[id=\"drawing-composite\"] [data-slot=\"engagement-status\"]");
  if (!await status.isVisible()) await toggle.click();
  await page.waitForFunction(() => /[1-9]\d* layers?/.test(document.querySelector("[id=\"drawing-composite\"] [data-slot=\"engagement-status\"]")?.textContent ?? ""), null, { timeout: 90000 });
  if (await status.isVisible()) await toggle.click();
  const open = async id => { const button = page.locator(`button[id=\"${id}\"]`).first(), panel = page.locator(`[data-slot=\"panel\"][id=\"framework.panelTab.${id}\"]`).first(); if (!await panel.isVisible()) await button.click(); await panel.waitFor(); return panel; };
  const artifact = await open("framework.panel.artifact"); await artifact.locator("[role=\"treeitem\"][id=\"panel:framework.panel.artifact/emblem-orange\"]").first().click();
  await open("framework.panel.inspection"); await open("framework.panel.catalogue"); await open("framework.panel.artifact");
  const snapshot = async label => { await page.evaluate(label => globalThis.__cameraProbe?.("marker", { label }), label); report.snapshots.push({ label, at: new Date().toISOString(), records: await page.evaluate(() => globalThis.__cameraRecords) }); };
  await snapshot("before-blank"); await page.screenshot({ path: join(dir, "before.png") });
  const picker = page.locator("[id=\"playground.navbar.fixture\"]").first(); await picker.click(); await page.getByRole("option", { name: "Blank Drawing", exact: true }).click();
  await page.evaluate(() => globalThis.__cameraProbe?.("marker", { label: "blank-clicked" }));
  await page.waitForTimeout(30000);
  if (!await status.isVisible().catch(() => false)) await toggle.click({ timeout: 5000 }).catch(() => undefined);
  report.finalStatus = await status.textContent({ timeout: 5000 }).catch(() => null);
  await snapshot("after-blank"); await page.screenshot({ path: join(dir, "after.png") });
  report.afterReceipt = await receipt();
  const markers = report.snapshots.at(-1).records.first.filter(row => row.kind === "instrumentation").flatMap(row => row.data.markers);
  for (const required of ["ledger-issued", "ledger-refused", "ledger-applied", "funnel-before-gate", "actor-dispatch", "actor-result", "generic-settlement", "load-begin", "load-release"]) assert(markers.includes(required), `Missing instrumentation ${required}`);
  report.status = report.errors.length || report.warnings.some(row => row.type === "error" || /refused: dispatch-failed/i.test(row.text)) ? "failed" : "observed";
  if (report.status === "failed") process.exitCode = 1;
} catch (error) { report.status = "failed"; report.failure = error.stack ?? String(error); process.exitCode = 1; }
finally { if (page && !page.isClosed()) { report.finalRecords = await page.evaluate(() => globalThis.__cameraRecords ?? null).catch(() => null); } await browser?.close().catch(() => undefined); await save(); }
