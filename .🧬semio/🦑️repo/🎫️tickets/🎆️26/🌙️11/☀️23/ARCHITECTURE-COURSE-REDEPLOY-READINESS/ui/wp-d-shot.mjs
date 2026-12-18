/** 📸 WP-D shots: node wp-d-shot.mjs <WxH> <light|dark> <hash,hash,..> [preview] → 🗑️generated/wp-d/shots/<WxH>-<scheme>-<hash>.png */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-d/shots");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const [vp = "375x812", scheme = "light", hashes = "physics", mode = ""] = process.argv.slice(2);
const [width, height] = vp.split("x").map(Number);
const phone = width < 768;
const BASE = "http://127.0.0.1:6069/";
const browser = await chromium.launch({ channel: "chromium" });
const context = await browser.newContext({ viewport: { width, height }, hasTouch: width < 1200, isMobile: phone, userAgent: phone ? UA : undefined, locale: "de-DE", colorScheme: scheme });
context.setDefaultTimeout(60000);
const page = await context.newPage();
await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 200)));
await page.goto(BASE + (mode.includes("preview") ? "?preview=1" : ""), { waitUntil: "domcontentloaded" });
await page.waitForTimeout(2500);
for (const hash of hashes.split(",")) {
  await page.evaluate((h) => { location.hash = h; }, hash);
  await page.waitForTimeout(1800);
  await page.screenshot({ path: join(out, `${vp}-${scheme}-${hash || "overview"}.png`), fullPage: mode.includes("full") });
}
await browser.close();
