/** 🎭️ Real-Chromium check of puzzle surfaces: repo launch policy (new headless, software WebGPU), warm-up load then judged reload, adapter report, console errors, full page and canvas screenshots. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const require = createRequire("/home/deck/semio/package.json");
const { chromium } = require("playwright");
const args = process.argv.slice(2);
const flag = (name, fallback) => { const at = args.indexOf(name); return at >= 0 ? args[at + 1] : fallback; };
const base = flag("--base", "http://localhost:6010/");
const out = resolve(flag("--out", join(import.meta.dirname, "🗑️generated", "js13-browser")));
const ready = flag("--ready", ".semio-board-2d-host[data-board-snapshot-parsed='true']");
const canvasSelector = flag("--canvas", ".semio-board-2d-host canvas:not([aria-hidden='true'])");
const only = flag("--ids", "").split(",").filter(Boolean);
const gpu = flag("--gpu", "swiftshader");
mkdirSync(out, { recursive: true });
const gpuArguments = gpu === "hardware"
  ? ["--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=vulkan", "--ignore-gpu-blocklist"]
  : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu", "--enable-features=Vulkan,WebGPU", "--use-vulkan=swiftshader", "--use-webgpu-adapter=swiftshader", "--ignore-gpu-blocklist"];
const benign = /Failed to load resource:.*\b40[0-9]\b/i;
const browser = await chromium.launch({ headless: true, channel: "chromium", args: gpuArguments });
const index = await fetch(new URL("index.json", base)).then((response) => response.json());
const entries = Object.values(index.entries).filter((entry) => entry.type === "story" && (only.length === 0 || only.includes(entry.id)));

async function pixels(page, png) {
  return page.evaluate(async (base64) => {
    const image = new Image();
    image.src = "data:image/png;base64," + base64;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width; canvas.height = image.height;
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
    const counts = new Map();
    for (let at = 0; at < data.length; at += 4) { const key = (data[at] << 16) | (data[at + 1] << 8) | data[at + 2]; counts.set(key, (counts.get(key) ?? 0) + 1); }
    const total = data.length / 4, top = Math.max(...counts.values());
    return { distinct: counts.size, nonBackground: Math.round((1 - top / total) * 10000) / 100 };
  }, png.toString("base64"));
}

const scratch = await (await browser.newContext()).newPage();
const results = [];
for (const entry of entries) {
  const url = new URL("iframe.html?id=" + encodeURIComponent(entry.id) + "&viewMode=story", base).href;
  const verdict = { story: entry.id, url, status: "failed", errors: [] };
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const page = await context.newPage();
  let collecting = false;
  page.on("pageerror", (error) => { if (collecting) verdict.errors.push("pageerror: " + error.message); });
  page.on("console", (message) => { if (collecting && message.type() === "error" && !benign.test(message.text())) verdict.errors.push("console: " + message.text().slice(0, 300)); });
  page.on("requestfailed", (request) => { if (collecting) verdict.errors.push("requestfailed: " + request.url().slice(-120)); });
  try {
    await page.goto(url, { waitUntil: "load", timeout: 60000 }).catch(() => {});
    await page.waitForTimeout(8000);
    collecting = true;
    await page.reload({ waitUntil: "load", timeout: 60000 });
    verdict.adapter = await page.evaluate(async () => {
      if (!navigator.gpu) return "no navigator.gpu";
      const adapter = await navigator.gpu.requestAdapter();
      if (!adapter) return "no adapter";
      const info = adapter.info ?? {};
      return { vendor: info.vendor, architecture: info.architecture, description: info.description, isFallbackAdapter: adapter.isFallbackAdapter };
    });
    await page.waitForSelector(ready, { timeout: 90000 });
    const canvas = page.locator(canvasSelector).first();
    await canvas.waitFor({ state: "visible", timeout: 60000 });
    await page.waitForTimeout(2500);
    await page.screenshot({ path: join(out, entry.id + "-page.png") });
    const shot = await canvas.screenshot({ path: join(out, entry.id + "-canvas.png") });
    verdict.pixels = await pixels(scratch, shot);
    verdict.status = "rendered";
  } catch (error) {
    verdict.detail = String(error.message ?? error).split("\n")[0];
    await page.screenshot({ path: join(out, entry.id + "-failure.png") }).catch(() => {});
  } finally { await context.close(); }
  results.push(verdict);
}
await browser.close();
writeFileSync(join(out, "js13-results.json"), JSON.stringify(results, null, 2));
for (const row of results) console.log(row.status.toUpperCase().padEnd(9), row.story, JSON.stringify(row.adapter), JSON.stringify(row.pixels ?? row.detail ?? ""), row.errors.length + " errors", row.errors.slice(0, 3).join(" | ").slice(0, 400));
