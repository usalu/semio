/** 🖱️ Click or drag on a story canvas in the repo-policy Chromium and compare screenshots and host data attributes before and after. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const { chromium } = createRequire("/home/deck/semio/package.json")("playwright");
const args = process.argv.slice(2);
const flag = (name, fallback) => { const at = args.indexOf(name); return at >= 0 ? args[at + 1] : fallback; };
const base = flag("--base", "http://localhost:6010/");
const id = flag("--id", "");
const mode = flag("--mode", "click");
const at = flag("--at", "500,344").split(",").map(Number);
const to = flag("--to", "700,300").split(",").map(Number);
const hostSelector = flag("--host", ".semio-board-2d-host");
const name = flag("--name", "interact");
const button = flag("--button", "left");
const out = resolve(flag("--out", join(import.meta.dirname, "🗑️generated", "js13-browser")));
mkdirSync(out, { recursive: true });
const gpuArguments = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu", "--enable-features=Vulkan,WebGPU", "--use-vulkan=swiftshader", "--use-webgpu-adapter=swiftshader", "--ignore-gpu-blocklist"];
const browser = await chromium.launch({ headless: true, channel: "chromium", args: gpuArguments });
const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 } })).newPage();
const errors = [];
page.on("pageerror", (error) => errors.push("pageerror: " + error.message));
const url = new URL("iframe.html?id=" + encodeURIComponent(id) + "&viewMode=story", base).href;
await page.goto(url, { waitUntil: "load" }).catch(() => {});
await page.waitForTimeout(6000);
await page.reload({ waitUntil: "load" });
await page.waitForSelector(hostSelector, { timeout: 90000 });
await page.waitForTimeout(4000);
const attributes = () => page.evaluate((selector) => {
  const host = document.querySelector(selector);
  return Object.fromEntries([...host.attributes].filter((a) => a.name.startsWith("data-")).map((a) => [a.name, a.value.slice(0, 200)]));
}, hostSelector);
const before = await attributes();
await page.screenshot({ path: join(out, name + "-before.png") });
if (mode === "click") await page.mouse.click(at[0], at[1]);
else { await page.mouse.move(at[0], at[1]); await page.mouse.down({ button }); await page.mouse.move((at[0] + to[0]) / 2, (at[1] + to[1]) / 2, { steps: 8 }); await page.mouse.move(to[0], to[1], { steps: 8 }); await page.mouse.up({ button }); }
await page.waitForTimeout(2500);
const after = await attributes();
await page.screenshot({ path: join(out, name + "-after.png") });
const changed = Object.keys({ ...before, ...after }).filter((key) => before[key] !== after[key]).map((key) => ({ key, before: before[key], after: after[key] }));
writeFileSync(join(out, name + ".json"), JSON.stringify({ id, mode, before, after, changed, errors }, null, 2));
console.log(JSON.stringify({ changed, errors }, null, 1).slice(0, 3000));
await browser.close();
