/** 📏 Design metrics of the course screens: accent-filled area share, smallest and median text, smallest touch target, widest content and title size, per screen and viewport. Usage: node design-metrics.mjs <vp,vp> [scheme] — prints one JSON line per screen; the acceptance numbers of 📐️design-spec.md are checked with it. */
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "375x812,1440x900", scheme = "light"] = process.argv.slice(2);
const screens = (process.env.SCREENS ?? ",quizzes,physics,prefs,board,badges,learner").split(",");
const measure = () => {
  const vw = innerWidth, vh = innerHeight, area = vw * vh;
  const rgb = c => { const m = c.match(/rgba?\(([^)]+)\)/) ?? c.match(/color\(srgb ([^)]+)\)/); if (!m) return null; const p = m[1].split(/[ ,\/]+/).filter(Boolean).map(Number); return c.startsWith("color(") ? [p[0] * 255, p[1] * 255, p[2] * 255, p[3] ?? 1] : [p[0], p[1], p[2], p[3] ?? 1]; };
  const accent = [255, 52, 79];
  let accentArea = 0; const sizes = []; let minTarget = Infinity; const small = [];
  for (const e of document.querySelectorAll("body *")) {
    const s = getComputedStyle(e); const r = e.getBoundingClientRect();
    if (s.display === "none" || s.visibility === "hidden" || r.width < 2 || r.height < 2) continue;
    const c = rgb(s.backgroundColor);
    if (c && c[3] > 0.6 && Math.abs(c[0] - accent[0]) < 12 && Math.abs(c[1] - accent[1]) < 12 && Math.abs(c[2] - accent[2]) < 12) { const w = Math.max(0, Math.min(r.right, vw) - Math.max(r.left, 0)), h = Math.max(0, Math.min(r.bottom, vh) - Math.max(r.top, 0)); accentArea += w * h; }
    if ([...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim()) && !e.closest("[data-pet],svg")) sizes.push(parseFloat(s.fontSize));
    if (e.matches('a[href],button,select,input:not([type=hidden]),[role=button],[role=tab],summary') && r.right > 0 && r.left < vw && r.bottom > 0 && r.top < vh) { const m = Math.min(r.width, r.height); minTarget = Math.min(minTarget, m); if (m < 44) small.push(`${(e.getAttribute("aria-label") || e.textContent || e.tagName).trim().slice(0, 18)} ${Math.round(r.width)}x${Math.round(r.height)}`); }
  }
  sizes.sort((a, b) => a - b);
  const h = document.querySelector('[data-slot="course-card-title-chip"] h1, [data-slot="course-card-title-chip"] h2, #course-main h1');
  const main = document.querySelector("#course-main") ?? document.body;
  return { accentPct: +(100 * accentArea / area).toFixed(1), minFont: sizes[0], medFont: sizes[sizes.length >> 1], titlePx: h ? parseFloat(getComputedStyle(h).fontSize) : null, minTarget: Math.round(minTarget), smallTargets: small.slice(0, 6), mainWidth: Math.round(main.getBoundingClientRect().width), docH: document.documentElement.scrollHeight, h1Count: document.querySelectorAll("h1").length };
};
for (const name of vpArg.split(",")) {
  const [width, height, cls] = VPS[name];
  const browser = await chromium.launch({ channel: "chromium" });
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale: "de-DE", colorScheme: scheme });
  context.setDefaultTimeout(150000);
  await context.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
  const page = await context.newPage();
  await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
  await page.waitForSelector("[data-course-grid]");
  for (const s of screens) {
    await page.evaluate(h => { location.hash = h; }, s);
    await page.waitForTimeout(1800);
    console.log(JSON.stringify({ vp: name, scheme, screen: s || "overview", ...(await page.evaluate(measure)) }));
  }
  await browser.close();
}
