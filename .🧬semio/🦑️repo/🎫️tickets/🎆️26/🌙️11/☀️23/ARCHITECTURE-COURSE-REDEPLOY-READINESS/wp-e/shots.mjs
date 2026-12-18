/** 📸 WP-E: the six introduction steps at the design viewports: a picture per step and the measured facts (bubble against target and its controls, visibility, control sizes). Usage: node shots.mjs <vp,vp|all> <light|dark|both> <de|en|both> [origin] */
import { createRequire } from "node:module";
import { mkdirSync, appendFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-e/shots");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "all", schemeArg = "light", langArg = "de", origin = "http://127.0.0.1:6070/"] = process.argv.slice(2);
const names = vpArg === "all" ? Object.keys(VPS) : vpArg.split(",");
const schemes = schemeArg === "both" ? ["light", "dark"] : [schemeArg];
const langs = langArg === "both" ? ["de", "en"] : [langArg];
const report = join(out, "report.jsonl");
const bubble = '[data-slot="introduction-coachmark"]';
const browser = await chromium.launch({ channel: "chromium" });
for (const name of names) for (const scheme of schemes) for (const lang of langs) {
  const [width, height, cls] = VPS[name];
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale: lang === "de" ? "de-DE" : "en-US", colorScheme: scheme });
  context.setDefaultTimeout(120000);
  const page = await context.newPage();
  const tag = `${name}-${scheme}-${lang}`;
  try {
    await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 150000 });
    await page.waitForSelector(`${bubble}[data-ready]`, { timeout: 150000 });
    for (let step = 1; step <= 6; step++) {
      await page.waitForTimeout(1300);
      await page.screenshot({ path: join(out, `${tag}-intro-${step}.png`), timeout: 60000 });
      const facts = await page.evaluate((selector) => {
        const box = document.querySelector(selector);
        if (!box) return null;
        const rect = (element) => { const r = element.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round); };
        const b = box.getBoundingClientRect();
        const target = document.querySelector('[data-introduced="true"]');
        const inter = (r) => !(b.right <= r[0] || r[2] <= b.left || b.bottom <= r[1] || r[3] <= b.top);
        const controls = target ? [...target.querySelectorAll("a[href],button,input,select,textarea,summary,[tabindex]:not([tabindex='-1'])")].map(rect).filter((r) => r[2] - r[0] > 0) : [];
        const t = target ? rect(target) : null;
        const buttons = [...box.querySelectorAll("button")].map((button) => { const r = button.getBoundingClientRect(); return [button.textContent.trim(), Math.round(r.width), Math.round(r.height)]; });
        const body = box.querySelector('[data-slot="introduction-coachmark-body"]');
        return { bubble: rect(box), mode: box.dataset.mode, side: box.dataset.side, target: t, targetVisible: t ? t[1] >= 0 && t[3] <= innerHeight : null, overlapsTarget: t ? inter(t) : false, overlapsControls: controls.filter(inter).length, inViewport: b.left >= 0 && b.top >= 0 && b.right <= innerWidth && b.bottom <= innerHeight, buttons, hyphens: getComputedStyle(box).hyphens, titleSize: parseFloat(getComputedStyle(box.querySelector('[data-slot="introduction-info-box-title"]')).fontSize), bodyScrolls: body.scrollHeight > body.clientHeight + 1, title: box.querySelector('[data-slot="introduction-info-box-title"]').textContent, progress: box.querySelector('[data-slot="introduction-progress"]').textContent, focusOnTitle: document.activeElement?.matches('[data-slot="introduction-info-box-title"]') };
      }, bubble);
      appendFileSync(report, JSON.stringify({ tag, step, ...facts }) + "\n");
      if (!facts) break;
      await page.locator(`${bubble} button[data-kind="primary"]`).click({ timeout: 8000 }).catch((e) => console.log(tag, step, "next fail", String(e).slice(0, 100)));
    }
  } catch (e) { console.log(tag, "ERR", String(e).split("\n")[0].slice(0, 200)); process.exitCode = 3; }
  await context.close();
}
await browser.close();
