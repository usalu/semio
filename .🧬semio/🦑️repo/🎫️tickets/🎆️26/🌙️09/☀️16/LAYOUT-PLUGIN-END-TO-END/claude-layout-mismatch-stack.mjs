/** 🧬️ Mismatch stack probe: patches `Error` in the page and every worker to print the stack of each `activation-mismatch` while the Artifact tab is clicked.
 * Usage: bun claude-layout-mismatch-stack.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
await context.addInitScript(() => {
  const Native = Error;
  const seen = new Set();
  const patched = new Proxy(Native, { construct(target, args, nt) { const e = Reflect.construct(target, args, nt); if (typeof args[0] === "string" && args[0].includes("activation-mismatch")) { const key = e.stack; if (!seen.has(key)) { seen.add(key); console.warn(`MISMATCH ${e.stack}`); } } return e; } });
  globalThis.Error = patched;
});
const page = await context.newPage();
const quiet = /g3d-probe|React DevTools|\[vite\]|TRACE/;
page.on("console", (m) => { if (!quiet.test(m.text())) out(`page.${m.type()} ${m.text().slice(0, 2500)}`); });
page.on("worker", (w) => w.on("console", (m) => { if (/MISMATCH|mismatch/.test(m.text())) out(`worker.${m.type()} ${m.text().slice(0, 2500)}`); }));
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
out("clicking artifact tab");
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }).catch((e) => out(`click ${e}`));
await page.waitForTimeout(8000);
out(`tree ${await page.evaluate(() => document.querySelectorAll('[role="treeitem"]').length)}`);
await browser.close();
