import assert from "node:assert/strict";
import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const swiftShader = ["--enable-unsafe-webgpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
const launches = [
  ["default", {}],
  ["headless shell SwiftShader", { args: swiftShader }],
  ["Chromium SwiftShader", { channel: "chromium", args: swiftShader }],
  ["Chromium Vulkan", chromiumWebGpu],
];
let available = false;
for (const [label, options] of launches) {
  const browser = await chromium.launch(options);
  try {
    const page = await browser.newPage();
    await page.route(origin.href, route => route.fulfill({ contentType: "text/html", body: "<title>WebGPU probe</title>" }));
    await page.goto(origin.href);
    const result = await page.evaluate(async () => {
      const adapter = await navigator.gpu?.requestAdapter();
      if (!adapter) return { adapter: null, secureContext: isSecureContext, gpu: !!navigator.gpu };
      const device = await adapter.requestDevice();
      const { architecture, description, isFallbackAdapter, vendor } = adapter.info;
      device.destroy();
      return { adapter: { architecture, description, isFallbackAdapter, vendor } };
    });
    console.log(JSON.stringify({ label, result }));
    available ||= result.adapter !== null;
  } finally {
    await browser.close();
  }
}
assert.ok(available, "Chromium created a WebGPU device");
