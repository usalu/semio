/** 🩻️ Checks whether the headless test browser can use canvas, WebGL and WebGPU on an empty page, without any semio code. Usage: bun claude-gpu-check.mjs [chromium flag]... */
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = process.env.SEMIO_PROBE_BROWSERS ?? repoToolCacheEnv("/Users/ueli/Documents/semio").PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, args: process.argv.slice(2) });
const checks = {
  canvas2d: () => { const c = document.createElement("canvas").getContext("2d"); c.fillRect(0, 0, 9, 9); return c.getImageData(0, 0, 1, 1).data[3]; },
  webgl: () => { const g = document.createElement("canvas").getContext("webgl2"); return g ? g.getParameter(g.VERSION) : "none"; },
  webgpu: async () => { const a = await navigator.gpu?.requestAdapter(); return a ? `${a.info?.vendor} ${a.info?.description}` : "none"; },
};
for (const [name, run] of Object.entries(checks)) {
  const page = await browser.newPage(); await page.goto("http://127.0.0.1:59512/favicon.ico").catch(() => {});
  console.log(name, await Promise.race([page.evaluate(run).catch((e) => String(e).slice(0, 120)), new Promise((r) => setTimeout(() => r("BLOCKED"), 12000))]));
}
await Promise.race([browser.close(), new Promise((r) => setTimeout(r, 3000))]);
process.exit(0);
