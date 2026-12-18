/** 📸 WP-A shots: bars, status pill and footer per viewport/scheme. Usage: node wp-a-shots.mjs <vp,vp|all> <light|dark|both> [hashes,comma] [lang] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-a2");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "all", schemeArg = "light", hashArg = ",prefs", lang = "de-DE"] = process.argv.slice(2);
const names = vpArg === "all" ? Object.keys(VPS) : vpArg.split(",");
const schemes = schemeArg === "both" ? ["light", "dark"] : [schemeArg];
const BASE = `http://127.0.0.1:${process.env.TEACHING_ARCHITECTURE_COURSE_PORT ?? "6066"}/`;
const browser = await chromium.launch({ channel: "chromium" });
for (const name of names) for (const scheme of schemes) {
  const [width, height, cls] = VPS[name];
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale: lang, colorScheme: scheme });
  context.setDefaultTimeout(90000);
  const page = await context.newPage();
  await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
  await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForSelector("[data-course-grid], .course-app", { timeout: 90000 });
  for (const h of hashArg.split(",")) {
    await page.evaluate(x => { location.hash = x; }, h);
    await page.waitForTimeout(1300);
    await page.screenshot({ path: join(out, `${name}-${scheme}-${h || "overview"}.png`) }).catch(e => console.log("fail", String(e).slice(0, 80)));
    const m = await page.evaluate(() => {
      const small = [...document.querySelectorAll(".course-app header :is(button,a,select,summary), .course-app footer :is(button,a,select,summary,label)")].filter(e => e.offsetParent !== null).map(e => { const r = e.getBoundingClientRect(); return [Math.round(r.width), Math.round(r.height), (e.getAttribute("aria-label") || e.textContent || "").trim().slice(0, 24)]; }).filter(x => x[0] < 44 || x[1] < 44);
      const h = document.querySelector("header")?.getBoundingClientRect(), f = document.querySelector("footer")?.getBoundingClientRect();
      return { header: h && Math.round(h.height), footer: f && Math.round(f.height), cls: document.querySelector(".course-app")?.getAttribute("data-course-class"), small, docW: document.documentElement.scrollWidth, root: getComputedStyle(document.documentElement).fontSize };
    });
    console.log(name, scheme, h || "overview", JSON.stringify(m));
  }
  await context.close();
}
await browser.close();
