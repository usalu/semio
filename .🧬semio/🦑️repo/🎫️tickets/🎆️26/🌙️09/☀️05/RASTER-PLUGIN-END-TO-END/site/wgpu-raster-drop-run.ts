/** 🧊️ Runs only with an explicitly authored, source-verifying WGPU Raster observation adapter. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import type { Browser } from "playwright";
import { launchChromium } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { verifyRasterWgpuDrop, type RasterWgpuPort } from "./wgpu-raster-drop-gate.ts";

const args = process.argv.slice(2), options = new Map<string, string>();
for (let at = 0; at < args.length; at += 2) {
  const key = args[at], value = args[at + 1];
  if (!key || !value || !["--serve", "--source-cut", "--adapter"].includes(key) || options.has(key)) throw Error("Expected --serve <local WGPU URL> --source-cut <full SHA-256> --adapter <observed adapter file>");
  options.set(key, value);
}
const serve = options.get("--serve"), cut = options.get("--source-cut"), adapter = options.get("--adapter");
if (!serve || !cut || !adapter || !/^[0-9a-f]{64}$/.test(cut)) throw Error("A local serve URL, full source-cut SHA-256 and real observation adapter are required");
const url = new URL(serve);
if (url.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(url.hostname)) throw Error("The WGPU playground must be local HTTP");
url.searchParams.set("plugin", "raster");
const module = await import(pathToFileURL(resolve(adapter)).href) as { createRasterWgpuPort?: () => RasterWgpuPort };
if (typeof module.createRasterWgpuPort !== "function") throw Error("Adapter must export createRasterWgpuPort; no projection adapter is bundled");
const port = module.createRasterWgpuPort();
for (const name of ["startProvenance", "verifySource", "prepare", "observe", "verifyTarget", "waitForNewImage", "exportPixels"] as const) assert.equal(typeof port[name], "function", `Adapter lacks ${name}`);
const controller = new AbortController();
const timer = setTimeout(() => controller.abort(new Error("WGPU drop witness exceeded its 180-second deadline")), 180_000);
let browser: Browser | undefined;
try {
  browser = await launchChromium({ args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", `--use-angle=${process.platform === "darwin" ? "metal" : process.platform === "win32" ? "d3d11" : "vulkan"}`] });
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1280, height: 900 } });
  const page = await context.newPage();
  await page.addInitScript(() => { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); });
  const aborted = new Promise<never>((_, reject) => controller.signal.addEventListener("abort", () => reject(controller.signal.reason), { once: true }));
  await Promise.race([(async () => { await port.startProvenance(page, controller.signal); await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 30_000 }); await verifyRasterWgpuDrop(page, port, cut, controller.signal); })(), aborted]);
  console.log("WGPU synthetic image/x-png drop matched the accepted Raster document and exported pixels");
} finally { clearTimeout(timer); controller.abort(); await browser?.close(); }
