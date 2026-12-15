/** 🧵️ Worker trace: loads the Layout page in full headless Chromium and prints page and worker console output, errors and the window UI status for a bounded time.
 * Usage: bun claude-layout-worker-trace.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH, SEMIO_TRACE_SECONDS)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout";
const seconds = Number(process.env.SEMIO_TRACE_SECONDS ?? 45);
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const quiet = /g3d-probe|React DevTools|\[vite\]/;
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const page = await context.newPage();
page.on("console", (m) => { if (!quiet.test(m.text())) out(`page.${m.type()} ${m.text().slice(0, 700)}`); });
page.on("pageerror", (e) => out(`pageerror ${String(e.stack ?? e).slice(0, 1200)}`));
page.on("requestfailed", (r) => out(`requestfailed ${r.url().slice(-160)} ${r.failure()?.errorText}`));
page.on("response", (r) => { if (r.status() >= 400) out(`http ${r.status()} ${r.url().slice(-160)}`); });
page.on("worker", (w) => {
  out(`worker+ ${w.url().slice(-160)}`);
  w.on("console", (m) => { if (!quiet.test(m.text())) out(`worker.${m.type()} ${m.text().slice(0, 700)}`); });
  w.on("close", () => out(`worker- ${w.url().slice(-120)}`));
});
await page.goto(url, { waitUntil: "domcontentloaded" });
while (Date.now() - t0 < seconds * 1000) {
  await new Promise((r) => setTimeout(r, 5000));
  const s = await page.evaluate(() => [...document.querySelectorAll("[data-surface-window-id]")].map((e) => `${e.getAttribute("data-surface-window-id")}:${e.querySelector("[data-ui-status]")?.getAttribute("data-ui-status") ?? "none"}:${e.querySelectorAll("canvas").length}c`).join(" ")).catch((e) => `evaluate failed ${e}`);
  out(`windows ${s}`);
}
await browser.close();
