/** 🌳️ Tree dump: opens the Artifact panel and prints every tree item (id, level, expanded, text) plus a screenshot to the generated folder.
 * Usage: bun claude-layout-tree-dump.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "claude");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true });
await page.waitForTimeout(6000);
const tab = () => page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true });
const count = () => page.evaluate(() => [...document.querySelectorAll('[role="treeitem"]')].map((e) => e.id.replace(/^[^/]*\//, "")).join(","));
console.log("open1", await count());
await tab(); await page.waitForTimeout(1500);
console.log("closed", await count());
await tab(); await page.waitForTimeout(6000);
console.log("open2", await count());
const items = await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"]')].map((e) => ({ id: e.id, lvl: e.getAttribute("aria-level"), exp: e.getAttribute("aria-expanded"), text: e.innerText.replace(/\s+/g, " ").slice(0, 80) })));
console.log(JSON.stringify(items, null, 1));
await page.screenshot({ path: join(out, "tree-dump.png") });
await browser.close();
