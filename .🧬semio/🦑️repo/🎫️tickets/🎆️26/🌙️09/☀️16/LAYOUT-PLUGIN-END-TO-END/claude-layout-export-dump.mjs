/** 📤️ Export dump: lists every DOM id and menu item mentioning export or transfer, after opening the document menu and the Command panel, with screenshots.
 * Usage: bun claude-layout-export-dump.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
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
const grab = (label) => page.evaluate((l) => ({ label: l, hits: [...document.querySelectorAll("[id],[role=menuitem]")].filter((e) => /export|transfer|pdf|svg|png/i.test(`${e.id} ${e.innerText ?? ""}`)).map((e) => `${e.id}|${e.getAttribute("role")}|${(e.innerText ?? "").replace(/\s+/g, " ").slice(0, 50)}`).slice(0, 40) }), label);
console.log(JSON.stringify(await grab("initial"), null, 1));
await page.locator('[data-tab-id="framework.category.command"]:visible, [id="framework.category.command"]').first().click({ force: true, timeout: 5000 }).catch((e) => console.log("command click", String(e).slice(0, 120)));
await page.waitForTimeout(2500);
console.log(JSON.stringify(await grab("command"), null, 1));
await page.screenshot({ path: join(out, "export-command.png") });
await page.locator('[id="command.category.transfer"]').first().click({ force: true, timeout: 5000 }).catch((e) => console.log("transfer click", String(e).slice(0, 120)));
await page.waitForTimeout(2500);
console.log(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id*=command]")].map((e) => `${e.id}|${(e.innerText ?? "").replace(/\s+/g, " ").slice(0, 40)}`).slice(0, 60)), null, 1));
await page.screenshot({ path: join(out, "export-transfer.png") });
await page.keyboard.press("Escape");
await page.getByText("Demo", { exact: true }).first().click({ force: true, timeout: 5000 }).catch((e) => console.log("demo click", String(e).slice(0, 120)));
await page.waitForTimeout(2000);
console.log(JSON.stringify(await grab("demo-menu"), null, 1));
await page.screenshot({ path: join(out, "export-demo.png") });
await browser.close();
