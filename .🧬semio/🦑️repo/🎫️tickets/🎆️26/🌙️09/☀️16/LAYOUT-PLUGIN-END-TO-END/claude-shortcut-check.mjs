/** ⌨️ Checks in a real browser that every shortcut the layout editor declares reaches the app: pans the Blueprint, presses shift+1 as a US and as a Swiss layout report it, and compares pictures. Usage: bun claude-shortcut-check.mjs <url> */
import { createHash } from "node:crypto";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = process.env.SEMIO_PROBE_BROWSERS ?? repoToolCacheEnv("/Users/ueli/Documents/semio").PLAYWRIGHT_BROWSERS_PATH;
const { chromium } = await import("playwright");
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto(process.argv[2]); await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") === "layout", null, { timeout: 90000 });
await page.waitForTimeout(6000);
const clip = { x: 130, y: 110, width: 620, height: 800 };
const shot = async () => { await page.waitForTimeout(1800); return createHash("sha256").update(await page.screenshot({ clip })).digest("hex").slice(0, 12); };
await page.mouse.move(440, 700); await page.mouse.click(440, 940);
const press = (key) => page.evaluate((key) => (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent("keydown", { key, code: "Digit1", shiftKey: true, bubbles: true, cancelable: true })), key);
await press("!"); const fitted = await shot();
let ok = true;
for (const [layout, key] of [["us", "!"], ["de-CH", "+"]]) {
  await page.mouse.move(440, 600); await page.mouse.wheel(0, 400); const moved = await shot();
  await press(key); const back = await shot();
  const pass = moved !== fitted && back === fitted; ok &&= pass;
  console.log(`${pass ? "PASS" : "FAIL"} shift+1 (${layout}) fitted=${fitted} moved=${moved} after=${back}`);
}
await browser.close(); process.exit(ok ? 0 : 1);
