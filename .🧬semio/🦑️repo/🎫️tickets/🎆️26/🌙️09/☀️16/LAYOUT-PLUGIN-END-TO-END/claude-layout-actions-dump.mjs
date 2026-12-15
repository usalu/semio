/** 🎬️ Actions dump: toggles the Blueprint engagement pane and prints every DOM id containing `engagement` or `action` before and after, plus a screenshot.
 * Usage: bun claude-layout-actions-dump.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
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
const ids = () => page.evaluate(() => [...document.querySelectorAll("[role=treeitem],[id]")].map((e) => `${e.id} [${e.getAttribute("role")}]`).filter((id) => /catalog|frame|page|action/i.test(id)));

await page.locator('[data-tab-id="framework.panel.catalogue"]:visible').first().click({ force: true }).catch((e) => console.log("toggle", String(e).slice(0, 200)));
await page.waitForTimeout(3000);
console.log("after", JSON.stringify(await ids(), null, 1));
await page.screenshot({ path: join(out, "actions-dump.png") });
await browser.close();
