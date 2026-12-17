/** ⎋️ Escape trace: selects frame-1 through the Artifact tree, presses Escape and prints selection, defaultPrevented, notices and console lines.
 * Usage: bun claude-layout-escape-trace.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
page.on("console", (m) => { if (!/React DevTools|\[vite\]/.test(m.text())) console.log(`page.${m.type()} ${m.text().slice(0, 400)}`); });
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
const selected = () => page.evaluate(() => [...document.querySelectorAll('[role="treeitem"]')].filter((e) => e.getAttribute("aria-selected") === "true").map((e) => e.id.replace(/^[^/]*\//, "")));
await page.evaluate(() => { window.__keys = []; window.addEventListener("keydown", (e) => window.__keys.push({ key: e.key, prevented: e.defaultPrevented, target: e.target?.tagName }), false); window.addEventListener("keydown", (e) => window.__keys.push({ phase: "capture", key: e.key, prevented: e.defaultPrevented, target: e.target?.tagName }), true); });
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }).catch(() => {});
await page.waitForTimeout(1500);
await page.locator('[role="treeitem"][id$="/frame-1"]').first().click({ force: true });
await page.waitForTimeout(1500);
console.log("after click", await selected());
console.log("active tool", await page.evaluate(() => [...document.querySelectorAll('[id*="tool"][aria-pressed="true"],[id*="tool"][data-active="true"],[data-tool-active="true"]')].map((e) => e.id)));
const panelOpen = () => page.evaluate(() => [...document.querySelectorAll('[id^="panel:framework.panel"]')].filter((e) => e.offsetParent !== null).map((e) => e.id.split("/")[0]).filter((v, i, a) => a.indexOf(v) === i));
console.log("panels open", await panelOpen());
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }).catch(() => {});
await page.waitForTimeout(1500);
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }).catch(() => {});
await page.waitForTimeout(1500);
const peek = async () => {
  const open = await panelOpen();
  const wasOpen = open.includes("panel:framework.panel.artifact");
  if (!wasOpen) { await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }); await page.waitForTimeout(1500); }
  const sel = await selected();
  if (!wasOpen) { await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }); await page.waitForTimeout(1000); }
  return { panels: open, selected: sel };
};
console.log("before", JSON.stringify(await peek()));
await page.locator('[role="treeitem"][id$="/frame-text-1"]').first().click({ force: true }).catch(() => {});
await page.waitForTimeout(2000);
console.log("after second click", JSON.stringify(await peek()));
for (let i = 1; i <= 4; i++) {
  await page.evaluate(() => { const el = document.activeElement; if (el && el !== document.body) el.blur(); });
  await page.keyboard.press("Escape");
  await page.waitForTimeout(2000);
  console.log(`escape ${i}`, JSON.stringify(await peek()));
}
console.log(JSON.stringify(await page.evaluate(() => window.__keys)));
await browser.close();
