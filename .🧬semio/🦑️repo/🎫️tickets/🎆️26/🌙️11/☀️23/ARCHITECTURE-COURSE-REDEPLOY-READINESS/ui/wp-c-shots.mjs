/** 📸 WP-C shots: overview, topic grid, locked, clips, assignments and the dock per viewport. Usage: node wp-c-shots.mjs <vp,vp|all> <light|dark|both> [pages comma list] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-c/shots");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "all", schemeArg = "light", pagesArg = "overview,quizzes,energy,ai,assignments,clips"] = process.argv.slice(2);
const names = vpArg === "all" ? Object.keys(VPS) : vpArg.split(",");
const schemes = schemeArg === "both" ? ["light", "dark"] : [schemeArg];
const pages = pagesArg.split(",");
const BASE = "http://127.0.0.1:6068/";
const browser = await chromium.launch({ channel: "chromium" });
for (const name of names) for (const scheme of schemes) {
  const [width, height, cls] = VPS[name];
  const context = await browser.newContext({ viewport: { width, height: process.env.TALL ? Number(process.env.TALL) : height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale: process.env.LOCALE ?? "de-DE", colorScheme: scheme });
  context.setDefaultTimeout(120000);
  const page = await context.newPage();
  await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
  for (let attempt = 0; ; attempt++) { try { await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 120000 }); break; } catch (e) { if (attempt > 6) throw e; await new Promise(r => setTimeout(r, 4000)); } }
  await page.waitForSelector("[data-course-grid]", { timeout: 120000 });
  for (const s of pages) {
    await page.evaluate(h => { location.hash = h === "overview" ? "" : h; }, s);
    await page.waitForTimeout(1400);
    await page.screenshot({ path: join(out, `${name}-${scheme}-${s}.png`), fullPage: false }).catch(e => console.log("shot fail", s, String(e).slice(0, 80)));
  }
  await context.close();
}
await browser.close();
