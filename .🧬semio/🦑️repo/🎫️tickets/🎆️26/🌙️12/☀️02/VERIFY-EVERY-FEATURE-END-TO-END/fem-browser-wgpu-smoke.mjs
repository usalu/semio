import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { saveFrameWorkerFaults, watchFrameWorkerFaults } from "./fem-wgpu-worker-faults.mjs";

const output = new URL("./🗑️generated/", import.meta.url);
const routes = JSON.parse(await readFile(new URL("./fem-browser-renderer-routes.json", import.meta.url), "utf8"));
const preflight = process.env.FEM_WGPU_PREFLIGHT === "1";
const diagnostics = process.env.FEM_WGPU_DIAGNOSTICS === "1";
const captureFault = diagnostics || process.env.FEM_WGPU_CAPTURE_FAULT === "1";
const suffix = process.env.FEM_WGPU_RESULT_SUFFIX ?? "";
const variant = process.env.FEM_WGPU_VARIANT ?? routes.variant;
const frameTimeout = Number(process.env.FEM_WGPU_FRAME_TIMEOUT_MS ?? 120000);
assert.match(suffix, /^[a-z0-9-]*$/u);
assert.ok(variant === "fem2d" || variant === "fem3d");
assert.ok(Number.isInteger(frameTimeout) && frameTimeout > 0 && frameTimeout <= 450000);
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const resultName = "fem-browser-wgpu-" + (preflight ? "preflight" : diagnostics ? "diagnostics" : captureFault ? "native-fault" : "smoke") + suffix;
const responses = [];
const requests = [];
const workers = [];
const failedRequests = [];
const errors = [];
const traces = [];
const observations = {};
const context = page.context();
context.on("request", request => requests.push(decodeURI(new URL(request.url()).pathname)));
context.on("requestfailed", request => failedRequests.push({ path: decodeURI(new URL(request.url()).pathname), error: request.failure()?.errorText }));
context.on("response", response => {
  const path = decodeURI(new URL(response.url()).pathname);
  if ([routes.rendererModule, routes.rendererWasm].includes(path) || path.includes("frame-worker") || response.status() >= 400) responses.push({ path, status: response.status(), contentType: response.headers()["content-type"] });
});
page.on("worker", worker => workers.push(decodeURI(new URL(worker.url()).pathname)));
page.on("pageerror", error => errors.push(error.message));
context.on("console", message => {
  const content = message.text();
  if (message.type() === "error") errors.push(content);
  if (diagnostics && /world3d|snapshot|trace/i.test(content)) traces.push(content);
});
try {
  if (!preflight || captureFault) await watchFrameWorkerFaults(page, !preflight || diagnostics);
  const rendererRequest = preflight && context.waitForEvent("request", { predicate: request => new URL(request.url()).pathname === routes.rendererModule, timeout: 30000 }).catch(error => error);
  const port = variant === "fem2d" ? 6127 : 6125;
  await page.goto(`http://127.0.0.1:${port}/?plugin=${variant}`, { waitUntil: "domcontentloaded" });
  if (rendererRequest) {
    const request = await rendererRequest;
    if (request instanceof Error) throw request;
    observations.rendererRequested = new URL(request.url()).pathname;
    assert.ok(responses.some(({ path, status, contentType }) => path === routes.frameWorker && status === 200 && contentType.includes("javascript")), "the real frame Worker receives JavaScript");
    assert.ok(!requests.some(path => path.includes(routes.reactHostPorts)), "WGPU boot does not load the React host ports");
    const stagedWorker = await readFile(new URL("fem-browser-frame-worker.js", output));
    const servedWorker = await context.request.get(new URL(routes.frameWorker, page.url()).href);
    const sha256 = bytes => createHash("sha256").update(bytes).digest("hex");
    observations.frameWorkerSha256 = sha256(await servedWorker.body());
    assert.equal(observations.frameWorkerSha256, sha256(stagedWorker), "the Vite worker matches the schema-owned producer");
    console.log(JSON.stringify({ ...observations, reactHostPortsRequested: false }));
  } else {
    const ready = page.locator(`html[data-semio-os-ready="${variant}"]`);
    const beacon = page.locator("[data-semio-os-ready],[data-semio-os-error]").first();
    await beacon.waitFor({ state: "attached", timeout: 240000 });
    observations.beacon = await beacon.evaluate(element => ({
      element: element.localName,
      ready: element.dataset.semioOsReady,
      error: element.dataset.semioOsError,
    }));
    assert.equal(await ready.count(), 1, "the native renderer Worker reported page readiness");
    await page.locator("canvas#semio-wgpu-canvas").waitFor({ state: "visible" });
    const kind = variant === "fem2d" ? "ComponentScene" : "World3d";
    const readFrame = () => page.evaluate(async kind => {
      const inspection = window.semioWgpuIntrospection;
      if (!inspection) return undefined;
      const [frameJson, chromeJson, meshJson] = await Promise.all([
        inspection.dumpFrameStats(),
        inspection.dumpChrome(),
        kind === "World3d" ? inspection.dumpMeshStats() : undefined,
      ]);
      if (!frameJson || !chromeJson || (kind === "World3d" && !meshJson)) return undefined;
      const frame = JSON.parse(frameJson);
      const chrome = JSON.parse(chromeJson);
      const mesh = meshJson ? JSON.parse(meshJson) : undefined;
      const windows = chrome.hits.filter(hit => hit.kind === kind && hit.windowId);
      return { frame, windows, mesh, generation: chrome.generation };
    }, kind);
    const deadline = Date.now() + frameTimeout;
    do {
      if (errors.some(error => /worker-(?:frame|runtime)-failed/u.test(error))) break;
      observations.latestFrame = await readFrame();
      const current = observations.latestFrame;
      const canvasDrawn = variant === "fem2d"
        ? current?.frame.drawCalls > 0
        : current?.frame.sceneDraws > 0 && current.frame.sceneInstances > 0 && current.mesh.surfaces.length > 0;
      if (canvasDrawn && current.generation > 0 && current.windows.length > 0) {
        observations.acceptedFrame = current;
        break;
      }
      await page.waitForTimeout(300);
    } while (Date.now() < deadline);
    assert.ok(observations.acceptedFrame, `the native renderer drew an accepted ${variant} window`);
    const windowIds = [...new Set(observations.acceptedFrame.windows.map(window => window.windowId))];
    observations.structures = await page.evaluate(async ids => Promise.all(ids.map(async id => JSON.parse(await window.semioWgpuIntrospection.dumpStructure(id)))), windowIds);
    assert.ok(responses.some(({ path, status }) => path === routes.rendererWasm && status === 200), "the page loaded the local renderer build");
    const nodes = observations.structures.reduce((total, structure) => total + structure.nodes.length, 0);
    assert.ok(nodes > 0, "the Worker published semantic output");
    assert.deepEqual(errors, [], "the FEM WGPU browser started without page errors");
    const { drawCalls, sceneDraws, sceneInstances } = observations.acceptedFrame.frame;
    console.log(JSON.stringify({ drawCalls, sceneDraws, sceneInstances, windows: observations.acceptedFrame.windows.length, nodes }));
  }
} finally {
  const text = await page.locator("body").innerText({ timeout: 3000 }).catch(() => "");
  if (!preflight || captureFault) observations.workerFaults = await saveFrameWorkerFaults(page, output, resultName);
  await writeFile(new URL(resultName + ".json", output), JSON.stringify({ text, workers, responses, failedRequests, errors, observations, traces }, null, 2));
  await page.screenshot({ path: fileURLToPath(new URL(resultName + ".png", output)), timeout: 8000 }).catch(() => {});
  await browser.close();
}
