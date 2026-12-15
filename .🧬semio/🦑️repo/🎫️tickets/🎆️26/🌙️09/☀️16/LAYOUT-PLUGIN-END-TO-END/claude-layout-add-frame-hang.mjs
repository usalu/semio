/** 🧊️ Add-frame hang probe: clicks the Catalogue rectangle row, then samples main-thread responsiveness and the tree for a bounded time, printing page and worker console output.
 * Usage: bun claude-layout-add-frame-hang.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH, SEMIO_TRACE_SECONDS)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const seconds = Number(process.env.SEMIO_TRACE_SECONDS ?? 90);
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const quiet = /React DevTools|\[vite\]/;
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
page.on("console", (m) => { if (!quiet.test(m.text())) out(`page.${m.type()} ${m.text().slice(0, 500)}`); });
page.on("pageerror", (e) => out(`pageerror ${String(e.stack ?? e).slice(0, 800)}`));
page.on("worker", (w) => w.on("console", (m) => { if (!quiet.test(m.text())) out(`worker.${m.type()} ${m.text().slice(0, 500)}`); }));
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
const ping = async (label) => {
  const a = Date.now();
  const r = await Promise.race([page.evaluate(() => document.querySelectorAll("canvas").length), new Promise((res) => setTimeout(() => res("TIMEOUT"), 20000))]);
  out(`${label} ping=${Date.now() - a}ms canvases=${r}`);
};
await ping("before");
const tab = async (id) => { await page.locator(`[data-tab-id="${id}"]:visible`).first().click({ force: true, timeout: 15000 }).then(() => out(`tab ${id} clicked`), (e) => out(`tab ${id} failed ${String(e).slice(0, 160)}`)); };
await tab("framework.panel.artifact");
await page.waitForTimeout(2500);
await ping("artifact open");
await tab("framework.panel.artifact");
await page.waitForTimeout(1000);
await ping("artifact closed");
while (Date.now() - t0 < seconds * 1000) { await ping("loop"); await new Promise((r) => setTimeout(r, 3000)); }
await browser.close();
