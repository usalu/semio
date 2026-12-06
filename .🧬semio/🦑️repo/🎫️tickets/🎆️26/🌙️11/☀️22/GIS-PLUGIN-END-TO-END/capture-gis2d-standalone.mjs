import assert from "node:assert/strict";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, devices } from "playwright";
import png from "pngjs";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const deviceFixture = resolve(ticket, "../../../🌙️08/☀️29/GIS-MAP-END-TO-END/🧪️devices.json");
const retained = process.env.SEMIO_GIS_CAPTURE_MODE === "retained";
const output = resolve(ticket, retained ? "🗑️generated/gis2d-retained-painted.png" : "🗑️generated/gis2d-standalone-painted.png");
const origin = new URL(process.env.SEMIO_GIS_CAPTURE_BASE_URL ?? "http://127.0.0.1:6040/");
assert(origin.protocol === "http:" && origin.hostname === "127.0.0.1" && origin.port && origin.pathname === "/" && !origin.username && !origin.password && !origin.search && !origin.hash, "Expected the announced GIS2D loopback URL");
const url = new URL("?example=demo", origin).href;
const config = JSON.parse(await readFile(deviceFixture, "utf8"));
assert.equal(config.shellReady, "gis2d");
assert.equal(config.selector, ".semio-tiled-map-host canvas");
assert(config.devices.some(row => row.name === "Desktop Chrome"));

function activeMapCanvas(page) {
  return page.locator(config.selector + ":visible").first();
}

async function waitForActiveMapCanvas(page, timeout) {
  const canvas = activeMapCanvas(page);
  const rendererAlert = page.locator(".semio-tiled-map-host [role=alert]").first();
  const waitForRenderState = () => Promise.race([
    canvas.waitFor({ state: "visible", timeout }).then(() => true),
    rendererAlert.waitFor({ state: "visible", timeout }).then(() => false),
  ]);
  if (await waitForRenderState() || await canvas.isVisible()) return canvas;
  const retry = rendererAlert.locator("..").getByRole("button", { name: "Retry", exact: true });
  assert(await retry.count() === 1, "GIS2D map renderer reported an unavailable state");
  console.log(JSON.stringify({ event: "gis2d-renderer-retry", message: await rendererAlert.textContent(), phase: await rendererAlert.getAttribute("data-map-renderer-failure") }));
  await retry.click({ timeout: 5000 });
  await rendererAlert.waitFor({ state: "hidden", timeout: 5000 });
  assert(await waitForRenderState() || await canvas.isVisible(), "GIS2D map renderer remained unavailable after Retry");
  return canvas;
}

async function traceMapBoot(context) {
  const page = await context.newPage();
  const debuggerSession = await context.newCDPSession(page);
  const scripts = new Map(), traces = [];
  debuggerSession.on("Debugger.scriptParsed", event => scripts.set(event.scriptId, event.url));
  debuggerSession.on("Debugger.paused", event => {
    const where = event.callFrames.slice(0, 12).map(frame => frame.url || scripts.get(frame.location.scriptId) || "");
    if (traces.length < 8 && where.some(name => /map-render-effects|WasmSessionLoader|TiledMapHost|surface/i.test(name))) {
      traces.push({ reason: event.reason, description: String(event.data?.description ?? "").slice(0, 650), where: where.filter(Boolean).slice(0, 8) });
    }
    void debuggerSession.send("Debugger.resume").catch(() => undefined);
  });
  const until = performance.now() + 18000;
  try {
    await debuggerSession.send("Debugger.enable");
    await debuggerSession.send("Debugger.setPauseOnExceptions", { state: "all" });
    await page.goto(url, { waitUntil: "domcontentloaded", timeout: 15000 });
    await page.locator(".semio-tiled-map-host [role=alert]").first().waitFor({ state: "visible", timeout: Math.max(1, Math.ceil(until - performance.now())) }).catch(() => undefined);
  } finally {
    await debuggerSession.send("Debugger.setPauseOnExceptions", { state: "none" }).catch(() => undefined);
    await debuggerSession.detach().catch(() => undefined);
    await page.close().catch(() => undefined);
    console.error(JSON.stringify({ event: "gis2d-caught-renderer-exceptions", traces }));
  }
}

function mapTilePath(request, mainFrame) {
  if (request.method() !== "GET" || !["fetch", "xhr"].includes(request.resourceType()) || request.serviceWorker() || request.frame() !== mainFrame) return;
  const { protocol, hostname, pathname } = new URL(request.url());
  if (protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(hostname)) return;
  if (/^(?:\/osm\/\d+\/\d+\/\d+\.png|\/vt\/\d+\/\d+\/\d+\.pbf)$/u.test(pathname)) return pathname;
}

function tileMediaMatches(path, header) {
  const media = header.split(";", 1)[0].trim();
  if (path.startsWith("/osm/")) return media === "image/png";
  return ["application/x-protobuf", "application/protobuf", "application/vnd.mapbox-vector-tile"].includes(media);
}

function paintedFrame(bytes) {
  const { data, width, height } = png.PNG.sync.read(bytes);
  const colors = [];
  for (let y = 1; y < 12; y++) for (let x = 1; x < 12; x++) {
    const offset = (Math.floor(y * height / 12) * width + Math.floor(x * width / 12)) * 4;
    colors.push([data[offset] >> 3, data[offset + 1] >> 3, data[offset + 2] >> 3].join(","));
  }
  return { width, height, colors, distinct: new Set(colors).size };
}

if (process.argv.length === 3 && process.argv[2] === "--preflight") {
  const mainFrame = {};
  const request = (url, frame = mainFrame, type = "fetch", verb = "GET") => ({ url: () => url, frame: () => frame, method: () => verb, resourceType: () => type, serviceWorker: () => null });
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/osm/2/1/1.png"), mainFrame), "/osm/2/1/1.png");
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/vt/2/1/1.pbf"), mainFrame), "/vt/2/1/1.pbf");
  assert.equal(mapTilePath(request("https://example.test/vt/2/1/1.pbf"), mainFrame), undefined);
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/vt/2/1/1.pbf", {}), mainFrame), undefined);
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/vt/2/1/1.pbf", mainFrame, "image"), mainFrame), undefined);
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/osm/2/1/1.pbf"), mainFrame), undefined);
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/osm/2/1/1.png", mainFrame, "fetch", "POST"), mainFrame), undefined);
  assert.equal(mapTilePath(request("http://127.0.0.1:6141/osm/splash.png"), mainFrame), undefined);
  assert.equal(tileMediaMatches("/osm/2/1/1.png", "image/png"), true);
  assert.equal(tileMediaMatches("/vt/2/1/1.pbf", "application/x-protobuf; charset=utf-8"), true);
  assert.equal(tileMediaMatches("/vt/2/1/1.pbf", "image/png"), false);
  const frame = new png.PNG({ width: 24, height: 24 });
  frame.data.fill(255);
  assert.equal(paintedFrame(png.PNG.sync.write(frame)).distinct, 1);
  for (let y = 0; y < frame.height; y++) for (let x = 0; x < frame.width; x++) frame.data[(y * frame.width + x) * 4] = Math.floor(x / 8) * 80;
  assert(paintedFrame(png.PNG.sync.write(frame)).distinct > 2);
  const browser = await chromium.launch({ channel: process.env.GIS_CHROMIUM_CHANNEL ?? "chrome" });
  try {
    const page = await browser.newPage();
    await page.setContent('<div class="semio-tiled-map-host"><canvas id="unavailable-map" style="visibility:hidden"></canvas><div role="alert">Renderer unavailable</div></div><div class="semio-tiled-map-host"><canvas id="visible-map" width="300" height="250"></canvas></div>');
    assert.equal(await activeMapCanvas(page).getAttribute("id"), "visible-map");
    await page.setContent('<div class="semio-tiled-map-host"><canvas id="retry-map" style="visibility:hidden" width="300" height="250"></canvas><div id="fallback"><p role="alert">Renderer unavailable</p><button onclick="document.querySelector(&quot;#retry-map&quot;).style.visibility=&quot;visible&quot;;document.querySelector(&quot;#fallback&quot;).remove()">Retry</button></div></div>');
    assert.equal(await (await waitForActiveMapCanvas(page, 5000)).getAttribute("id"), "retry-map");
    const seen = new Set(), served = [];
    await page.route(url => url.origin === origin.origin, route => {
      const path = new URL(route.request().url()).pathname;
      return route.fulfill({ contentType: path.endsWith(".pbf") ? "application/x-protobuf" : "text/html", body: "fixture" });
    });
    page.on("request", request => {
      const path = mapTilePath(request, page.mainFrame());
      if (path) seen.add(path);
    });
    page.on("response", response => {
      const path = mapTilePath(response.request(), page.mainFrame());
      if (path && response.ok() && tileMediaMatches(path, response.headers()["content-type"] ?? "")) served.push(path);
    });
    await page.goto(new URL("/gis-capture-preflight", origin).href);
    await page.evaluate(async () => {
      for (const path of ["/vt/2/1/1.pbf", "/vt/not-a-tile.pbf"]) await (await fetch(path)).text();
    });
    assert.deepEqual([...seen], ["/vt/2/1/1.pbf"]);
    assert.deepEqual(served, ["/vt/2/1/1.pbf"]);

  } finally { await browser.close(); }
  console.log(JSON.stringify({ event: "preflight", selector: config.selector, shell: config.shellReady, blankRejected: true, paintedAccepted: true, output }));
} else {
  assert.equal(process.argv.length, 2, "usage: capture-gis2d-standalone.mjs [--preflight]");
  await mkdir(resolve(ticket, "🗑️generated"), { recursive: true });
  await rm(output, { force: true });
  const health = await fetch(url, { signal: AbortSignal.timeout(5000) });
  assert(health.ok, "GIS2D playground HTTP " + health.status);
  await health.body?.cancel();
  const browser = await chromium.launch({ channel: process.env.GIS_CHROMIUM_CHANNEL ?? "chrome" });
  try {
    const { defaultBrowserType, ...device } = devices["Desktop Chrome"];
    assert.equal(defaultBrowserType, "chromium");
    const context = await browser.newContext({ ...device, locale: "en-US" });
    const errors = [], consoleIssues = [], requestFailures = [], assetResponses = [], delivered = new Set(), pending = new Set();
    let page;
    try {
      page = await context.newPage();
      let lastCompletion = 0;
      const tile = request => mapTilePath(request, page.mainFrame());
      page.on("pageerror", error => errors.push(String(error)));
      page.on("console", value => {
        if (["error", "warning"].includes(value.type()) && consoleIssues.length < 15) consoleIssues.push(value.text().slice(0, 360));
      });
      page.on("request", request => { if (tile(request)) pending.add(request); });
      page.on("response", response => {
        const { pathname } = new URL(response.url());
        if (assetResponses.length < 20 && (response.status() >= 400 || /\.wasm$/u.test(pathname))) {
          assetResponses.push({ pathname, status: response.status(), contentType: response.headers()["content-type"] });
        }
      });
      page.on("requestfinished", async request => {
        if (!pending.has(request)) return;
        try {
          const response = await request.response(), path = tile(request);
          if (path && response?.ok() && tileMediaMatches(path, response.headers()["content-type"] ?? "")) delivered.add(path);
        }
        finally { pending.delete(request); lastCompletion = performance.now(); }
      });
      page.on("requestfailed", request => {
        if (pending.delete(request)) lastCompletion = performance.now();
        if (requestFailures.length < 15) requestFailures.push({ pathname: new URL(request.url()).pathname, error: request.failure()?.errorText });
      });
      const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: config.surfaceTimeoutMs });
      assert(response?.ok(), "GIS2D page HTTP " + response?.status());
      const shell = page.locator("[data-shell-ready], [data-shell-error], [data-shell-not-found]").first();
      await shell.waitFor({ state: "attached", timeout: config.surfaceTimeoutMs });
      assert.equal(await shell.getAttribute("data-shell-ready"), config.shellReady, "GIS2D shell did not become ready");
      const canvas = await waitForActiveMapCanvas(page, config.surfaceTimeoutMs);
      const box = await canvas.boundingBox();
      assert(box && box.width >= 120 && box.height >= 120, "GIS2D map canvas is too small");
      const deadline = performance.now() + config.surfaceTimeoutMs;
      let last, stable = 0, captured = false;
      while (performance.now() < deadline) {
        const bytes = await canvas.screenshot({ timeout: Math.max(1, Math.ceil(deadline - performance.now())), scale: "css", animations: "disabled" });
        const frame = paintedFrame(bytes), signature = JSON.stringify(frame);
        stable = signature === last ? stable + 1 : 0;
        last = signature;
        if (frame.distinct > 2 && delivered.size > 0 && pending.size === 0 && performance.now() - lastCompletion >= 200 && stable > 0) {
          assert.deepEqual(errors, [], "GIS2D page errors before capture");
          await writeFile(output, bytes, { flag: "wx" });
          console.log(JSON.stringify({ event: "gis2d-standalone-painted", url, output, frame: { width: frame.width, height: frame.height, distinct: frame.distinct }, deliveredTiles: delivered.size, renderer: await canvas.getAttribute("data-map-renderer"), role: retained ? "retained-gis2d-map" : "standalone-gis2d-map" }));
          captured = true;
          break;
        }
        await new Promise(resolve => setTimeout(resolve, 80));
      }
      assert(captured, "GIS2D map did not produce a verified painted tile frame");
    } catch (error) {
      const facts = await page?.evaluate(selector => ({
        webGpuAvailable: Boolean(navigator.gpu),
        alerts: [...document.querySelectorAll(".semio-tiled-map-host [role=alert]")].map(node => ({ message: node.textContent?.trim().slice(0, 360), phase: node.getAttribute("data-map-renderer-failure") })),
        canvases: [...document.querySelectorAll(selector)].map(node => {
          const box = node.getBoundingClientRect();
          return { width: box.width, height: box.height, visibility: getComputedStyle(node).visibility, ariaHidden: node.getAttribute("aria-hidden"), surface: node.closest(".semio-tiled-map-host")?.getAttribute("data-surface-id"), renderer: node.getAttribute("data-map-renderer") };
        }),
      }), config.selector).catch(() => undefined);
      console.error(JSON.stringify({ event: "gis2d-renderer-diagnostics", facts, errors: errors.slice(0, 15), consoleIssues, requestFailures, assetResponses }));
      if (facts?.canvases.some(candidate => candidate.ariaHidden === "true")) await traceMapBoot(context).catch(() => undefined);
      throw error;
    } finally { await context.close(); }
  } finally { await browser.close(); }
}
