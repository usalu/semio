import assert from "node:assert/strict";
import { createServer } from "node:http";
import { chromium } from "@playwright/test";

const server = createServer((_request, response) => { response.writeHead(200, { "content-type": "text/html" }); response.end("<!doctype html><title>Graphics prerequisite</title>"); });
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
let browser;
try {
  browser = await chromium.launch({ args: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"] });
  const page = await browser.newPage({ locale: "en-US" });
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  const result = await page.evaluate(async () => {
    const canvas2d = document.createElement("canvas"); canvas2d.width = canvas2d.height = 1;
    const context2d = canvas2d.getContext("2d");
    context2d.fillStyle = "rgb(51, 102, 153)"; context2d.fillRect(0, 0, 1, 1);
    const pixel2d = [...context2d.getImageData(0, 0, 1, 1).data];
    const canvas = document.createElement("canvas"); canvas.width = canvas.height = 1;
    const gl = canvas.getContext("webgl2", { preserveDrawingBuffer: true });
    let webgl2 = null;
    if (gl) {
      gl.clearColor(51 / 255, 102 / 255, 153 / 255, 1); gl.clear(gl.COLOR_BUFFER_BIT);
      const pixel = new Uint8Array(4); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
      const debug = gl.getExtension("WEBGL_debug_renderer_info");
      webgl2 = { pixel: [...pixel], error: gl.getError(), version: gl.getParameter(gl.VERSION), renderer: debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER) };
    }
    let webgpu = { available: !!navigator.gpu, adapter: false, error: null };
    if (navigator.gpu) {
      try {
        const adapter = await Promise.race([navigator.gpu.requestAdapter(), new Promise((_, reject) => setTimeout(() => reject(Error("adapter timeout")), 10000))]);
        webgpu = { available: true, adapter: !!adapter, info: adapter?.info ? { vendor: adapter.info.vendor, architecture: adapter.info.architecture, device: adapter.info.device, description: adapter.info.description } : null, error: null };
      } catch (error) { webgpu.error = String(error); }
    }
    return { userAgent: navigator.userAgent, pixel2d, webgl2, webgpu };
  });
  console.log(JSON.stringify({ browser: browser.version(), flags: ["--enable-unsafe-webgpu", "--enable-unsafe-swiftshader", "--use-angle=swiftshader"], result }));
  assert.deepEqual(result.pixel2d, [51, 102, 153, 255]);
  assert(result.webgl2, "WebGL2 unavailable");
  assert.deepEqual(result.webgl2.pixel, [51, 102, 153, 255]);
  assert.equal(result.webgl2.error, 0);
} finally { await browser?.close(); await new Promise(resolve => server.close(resolve)); }
