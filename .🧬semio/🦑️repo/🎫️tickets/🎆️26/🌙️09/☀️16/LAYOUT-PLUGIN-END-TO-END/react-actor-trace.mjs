/** 🧭 Observes actual worker messages while the Layout page boots. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
const ticket = dirname(fileURLToPath(import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(join(ticket, "../../../../../../..")).PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ channel: "chromium", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1900, height: 1200 } });
  const projection = [];
  page.on("console", message => { if (message.text().startsWith("LAYOUT_TRACE ")) projection.push(message.text().slice(13)); });
  let instrumented = false;
  await page.route("**/*", async route => {
    const url = decodeURIComponent(route.request().url());
    if (!url.includes("module-loader") || !url.includes("PluginRuntime")) return route.continue();
    const response = await route.fetch(); let body = await response.text();
    const needle = 'return hopTrace.timeAsync("refresh.project",';
    if (body.includes(needle)) {
      body = body.replace(needle, 'console.log("LAYOUT_TRACE "+JSON.stringify({kind:"request",instanceId,request})); return hopTrace.timeAsync("refresh.project",');
      body = body.replace('ownedUiRefreshResponse(instanceId, actorId, request, routeHostEffects(instanceId, effects, documentPort))', 'Promise.resolve(ownedUiRefreshResponse(instanceId, actorId, request, routeHostEffects(instanceId, effects, documentPort))).then(value => { console.log("LAYOUT_TRACE "+JSON.stringify({kind:"response",instanceId,value})); return value; })');
      instrumented = true;
    }
    await route.fulfill({ response, body });
  });
  await page.addInitScript(() => {
    const records = []; window.__layoutTrace = records;
    const capture = (direction, value) => { if (records.length >= 500 || value == null) return; try { const json = JSON.stringify(value, (key, v) => v instanceof Uint8Array ? { bytes: v.length, text: new TextDecoder().decode(v).slice(0, 30000) } : v); if (json && /surface|patch|render|layout-blueprint|layout-preview/i.test(json)) records.push({ direction, data: json.slice(0, 30000) }); } catch {} };
    const OriginalWorker = window.Worker;
    window.Worker = class extends OriginalWorker { constructor(...args) { super(...args); this.addEventListener("message", e => capture("in", e.data)); } postMessage(message, transfer) { capture("out", message); return super.postMessage(message, transfer); } };
    const originalPost = MessagePort.prototype.postMessage;
    MessagePort.prototype.postMessage = function(message, transfer) { capture("port-out", message); return originalPost.call(this, message, transfer); };
    const descriptor = Object.getOwnPropertyDescriptor(MessagePort.prototype, "onmessage");
    Object.defineProperty(MessagePort.prototype, "onmessage", { ...descriptor, set(callback) { return descriptor.set.call(this, typeof callback === "function" ? function(event) { capture("port-in", event.data); return callback.call(this, event); } : callback); } });
  });
  await page.goto(process.env.SEMIO_PROBE_URL, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 180000 });
  await page.waitForTimeout(5000);
  const trace = await page.evaluate(() => window.__layoutTrace);
  writeFileSync(join(ticket, "🗑️generated/react-actor-trace.json"), JSON.stringify({ instrumented, projection, trace }, null, 2));
  console.log(`Instrumented ${instrumented}; captured ${projection.length} projection records and ${trace.length} matching worker/port messages`);
} finally { await browser.close(); }
