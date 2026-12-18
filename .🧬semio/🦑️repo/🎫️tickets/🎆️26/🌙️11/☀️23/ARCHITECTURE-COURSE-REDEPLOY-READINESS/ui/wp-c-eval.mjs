/** 🔬 Evaluates a JS expression in the course page at a viewport: node wp-c-eval.mjs <w>x<h> <hash> '<js>' */
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const [size, hash, js] = process.argv.slice(2);
const [w, h] = size.split("x").map(Number);
const browser = await chromium.launch({ channel: "chromium" });
const context = await browser.newContext({ viewport: { width: w, height: h }, hasTouch: w < 800, isMobile: w < 480, locale: process.env.LOCALE ?? "de-DE", colorScheme: process.env.SCHEME ?? "light" });
const page = await context.newPage();
await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
for (let attempt = 0; ; attempt++) { try { await page.goto("http://127.0.0.1:6068/", { waitUntil: "domcontentloaded", timeout: 120000 }); break; } catch (e) { if (attempt > 6) throw e; await new Promise(r => setTimeout(r, 4000)); } }
await page.waitForSelector("[data-course-grid]");
if (hash) await page.evaluate(x => { location.hash = x; }, hash);
await page.waitForTimeout(1500);
console.log(JSON.stringify(await page.evaluate(js), null, 1));
await browser.close();
