import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { watchFrameWorkerFaults } from "./fem-wgpu-worker-faults.mjs";
const observations = { errors: [], responses: [] };
const frameTimeout = Number(process.env.FEM_WGPU_FRAME_TIMEOUT_MS ?? 120000);
const suffix = process.env.FEM_WGPU_RESULT_SUFFIX ?? "";
assert.match(suffix, /^[a-z0-9-]*$/u);
assert.ok(Number.isInteger(frameTimeout) && frameTimeout > 0 && frameTimeout <= 450000);
const evidence = new URL(`./🗑️generated/fem-wgpu-2d-smoke${suffix}.json`, import.meta.url);
const screenshot = new URL(`./🗑️generated/fem-wgpu-2d-smoke${suffix}.png`, import.meta.url);
const browser = await chromium.launch(chromiumWebGpu);
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await watchFrameWorkerFaults(page, true);
  page.on("pageerror", error => observations.errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") observations.errors.push(message.text()); });
  page.on("response", response => { const url = new URL(response.url()); if (url.pathname.includes("renderer-modules/wgpu")) observations.responses.push({ path: url.pathname, status: response.status() }); });
  await page.goto("http://127.0.0.1:6127/?plugin=fem2d", { waitUntil: "domcontentloaded" });
  await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().waitFor({ state: "attached", timeout: 90000 });
  observations.beacon = await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().evaluate(element => ({ ready: element.dataset.semioOsReady, error: element.dataset.semioOsError }));
  assert.equal(observations.beacon.ready, "fem2d");
  await page.locator("canvas#semio-wgpu-canvas").waitFor({ state: "visible" });
  const until = Date.now() + frameTimeout;
  do {
    observations.state = await page.evaluate(async () => {
      const i = window.semioWgpuIntrospection;
      if (!i) return null;
      const [frame, chrome] = await Promise.all([i.dumpFrameStats(), i.dumpChrome()]);
      return frame && chrome ? { frame: JSON.parse(frame), chrome: JSON.parse(chrome) } : null;
    });
    if (observations.state?.frame.drawCalls > 0 && observations.state.chrome.hits.some(hit => hit.kind === "ComponentScene" && hit.windowId?.startsWith("fem2d-"))) break;
    await page.waitForTimeout(300);
  } while (Date.now() < until);
  assert.ok(observations.state?.frame.drawCalls > 0);
  const windows = observations.state.chrome.hits.filter(hit => hit.kind === "ComponentScene" && hit.windowId?.startsWith("fem2d-"));
  assert.ok(windows.length, "a Canvas2d window was rendered");
  observations.structures = await page.evaluate(async ids => Promise.all(ids.map(async id => JSON.parse(await window.semioWgpuIntrospection.dumpStructure(id)))), [...new Set(windows.map(hit => hit.windowId))]);
  assert.ok(observations.structures.some(row => row.nodes.length > 0), "semantic nodes were published");
  assert.ok(observations.responses.some(row => row.path.endsWith("_bg.wasm") && row.status === 200));
  assert.deepEqual(observations.errors, []);
  await page.screenshot({ path: fileURLToPath(screenshot) });
  console.log(JSON.stringify({ beacon: observations.beacon, draws: observations.state.frame.drawCalls, windows: windows.length, nodes: observations.structures.reduce((n, row) => n + row.nodes.length, 0) }));
} finally {
  await writeFile(evidence, JSON.stringify(observations, null, 2));
  await browser.close();
}
