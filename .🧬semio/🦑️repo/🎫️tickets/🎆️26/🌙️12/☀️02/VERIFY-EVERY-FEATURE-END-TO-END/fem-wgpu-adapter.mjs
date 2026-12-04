import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const browser = await chromium.launch(chromiumWebGpu);
try {
  const page = await browser.newPage();
  const url = "http://127.0.0.1:6127/fem-webgpu-adapter-probe";
  await page.route(url, route => route.fulfill({ contentType: "text/html", body: "<title>FEM WebGPU adapter</title>" }));
  await page.goto(url);
  const result = await page.evaluate(async () => {
    const adapter = await navigator.gpu?.requestAdapter();
    if (!adapter) return null;
    const device = await adapter.requestDevice();
    await device.queue.onSubmittedWorkDone();
    device.destroy();
    const { vendor, architecture, description, isFallbackAdapter } = adapter.info;
    return { vendor, architecture, description, isFallbackAdapter };
  });
  assert.ok(result, "The FEM Chromium settings acquired a WebGPU adapter and device");
  await writeFile(new URL("./🗑️generated/fem-wgpu-adapter.json", import.meta.url), JSON.stringify(result, null, 2));
  console.log(JSON.stringify(result));
} finally {
  await browser.close();
}
