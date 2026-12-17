/** 🗑️ Delete/undo probe: select frame-1 from the Artifact tree, delete it from the canvas context menu, undo with Control+z, printing frame ids and selection after each step.
 * Usage: bun claude-layout-delete-undo.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
page.on("console", (m) => { if (/refused|error|fault|panic/i.test(m.text())) out(`page.${m.type()} ${m.text().slice(0, 300)}`); });
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
const snap = (label) => page.evaluate((l) => `${l}: ` + [...document.querySelectorAll('[role="treeitem"]')].map((e) => `${e.id.replace(/^[^/]*\//, "")}${e.getAttribute("aria-selected") === "true" ? "*" : ""}`).join(","), label).then(out);
const tab = () => page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true });
await tab(); await page.waitForTimeout(2500);
await snap("open");
await page.locator('[role="treeitem"][id$="/frame-1"]').first().click({ force: true });
await page.waitForTimeout(1500);
await snap("after click frame-1");
await tab(); await page.waitForTimeout(1000);
const box = await page.locator('[data-surface-id="window:layout-blueprint"] canvas').first().boundingBox();
await page.mouse.click(box.x + box.width * 0.85, box.y + box.height * 0.75, { button: "right" });
await page.waitForTimeout(1000);
out(`menu: ${await page.evaluate(() => [...document.querySelectorAll('[role="menuitem"]')].map((e) => e.innerText.replace(/\s+/g, " ")).join(" | "))}`);
await page.locator('[role="menuitem"]').filter({ hasText: /delete|l.schen/i }).first().click({ timeout: 5000 }).catch((e) => out(`delete click ${String(e).slice(0, 120)}`));
await page.waitForTimeout(2500);
await tab(); await page.waitForTimeout(2500);
await snap("after delete");
await tab(); await page.waitForTimeout(800);
await page.evaluate(() => { const el = document.activeElement; if (el && el !== document.body) el.blur(); });
await page.keyboard.press("Control+z");
await page.waitForTimeout(3000);
await tab(); await page.waitForTimeout(2500);
await snap("after undo");
await page.keyboard.press("Escape");
await browser.close();
