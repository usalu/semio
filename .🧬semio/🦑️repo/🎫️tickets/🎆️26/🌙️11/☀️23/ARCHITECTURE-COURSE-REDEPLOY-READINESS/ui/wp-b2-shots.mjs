/** 📸 WP-B shots: settings per viewport and scheme, with accent-area and size metrics. Usage: node wp-b-shots.mjs <vp,vp|all> <light|dark|both> [hash,...] [--locale en|de] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-b2");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1024x768": [1024, 768, "desktop"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "all", schemeArg = "light", pagesArg = "prefs"] = process.argv.slice(2);
const locale = process.env.LOCALE ?? "de-DE";
const names = vpArg === "all" ? Object.keys(VPS) : vpArg.split(",");
const schemes = schemeArg === "both" ? ["light", "dark"] : [schemeArg];
const BASE = "http://127.0.0.1:6061/";
const browser = await chromium.launch({ channel: "chromium" });
for (const name of names) for (const scheme of schemes) {
  const [width, height, cls] = VPS[name];
  const context = await browser.newContext({ viewport: { width, height: process.env.TALL ? Number(process.env.TALL) : height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale, colorScheme: scheme });
  context.setDefaultTimeout(120000);
  const page = await context.newPage();
  page.on("pageerror", e => console.log("pageerror", String(e).slice(0, 200)));
  page.on("crash", () => console.log("CRASH"));
  await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
  for (let attempt = 0; ; attempt++) { try { await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 120000 }); break; } catch (e) { if (attempt > 6) throw e; await new Promise(r => setTimeout(r, 4000)); } }
  await page.waitForSelector("[data-course-grid], .course-app", { timeout: 120000 });
  for (const s of pagesArg.split(",")) {
    await page.evaluate(h => { location.hash = h; }, s);
    await page.waitForTimeout(1600);
    const tag = `${name}-${scheme}-${locale.slice(0, 2)}-${s}`;
    await page.screenshot({ path: join(out, `${tag}.png`) });
    const m = await page.evaluate(() => {
      const rgb = c => { const m = /rgba?\((\d+), (\d+), (\d+)/.exec(c); return m ? [+m[1], +m[2], +m[3]] : null; };
      const accent = rgb(getComputedStyle(document.querySelector(".course-app")).getPropertyValue("--course-accent").trim().startsWith("#") ? (() => { const h = getComputedStyle(document.querySelector(".course-app")).getPropertyValue("--course-accent").trim(); const n = parseInt(h.slice(1), 16); return `rgb(${n >> 16}, ${(n >> 8) & 255}, ${n & 255})`; })() : "");
      let area = 0;
      for (const e of document.querySelectorAll("body *")) { const s = getComputedStyle(e); const c = rgb(s.backgroundColor); if (!c || !accent || s.backgroundColor.startsWith("rgba(0, 0, 0, 0")) continue; if (Math.abs(c[0] - accent[0]) + Math.abs(c[1] - accent[1]) + Math.abs(c[2] - accent[2]) < 12) { const r = e.getBoundingClientRect(); area += Math.max(0, Math.min(r.right, innerWidth) - Math.max(r.left, 0)) * Math.max(0, Math.min(r.bottom, innerHeight) - Math.max(r.top, 0)); } }
      const h1 = document.querySelector("h1");
      const small = [...document.querySelectorAll("main *, [role=main] *")].filter(e => e.childNodes.length && [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim()) && parseFloat(getComputedStyle(e).fontSize) < 12).length;
      const targets = [...document.querySelectorAll("main button, main label.course-switch-row, main label.course-radio-card, main a[href]")].map(e => e.getBoundingClientRect()).filter(r => r.width > 0).map(r => Math.round(Math.min(r.width, r.height)));
      return { accentPct: +(100 * area / (innerWidth * innerHeight)).toFixed(2), h1: h1 ? Math.round(parseFloat(getComputedStyle(h1).fontSize)) : null, h1Count: document.querySelectorAll("h1").length, minTarget: Math.min(...targets), small12: small, docW: document.documentElement.scrollWidth, vw: innerWidth, rootFont: getComputedStyle(document.documentElement).fontSize };
    });
    console.log(JSON.stringify({ tag, ...m }));
  }
  await context.close();
}
await browser.close();
