import { createRequire } from "node:module";
import { join } from "node:path";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
import cases from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🧬️idiom.cases.json" with { type: "json" };
const root = "/Users/ueli/Documents/semio";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${root}/node_modules/`);
const g = cases.geometry;
const browser = await require("playwright-core").chromium.launch({ channel: "chromium" });
const lum = (c) => { const [r, gg, b] = c.map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * gg + 0.0722 * b; };
const rgb = (s) => s.match(/[\d.]+/g).slice(0, 3).map(Number);
const ratio = (a, b) => { const [x, y] = [lum(rgb(a)), lum(rgb(b))].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
const read = (page, sel) => page.evaluate((s) => { const e = document.querySelector(s); if (!e) return null; const c = getComputedStyle(e); return { text: e.textContent.trim().slice(0, 20), bg: c.backgroundColor, fg: c.color, outline: c.outlineStyle === "none" ? null : c.outlineColor, w: c.outlineWidth }; }, sel);
const bad = [];
const log = (tag, o) => { if (!o) return console.log("none", tag); const t = ratio(o.fg, o.bg); const r = o.outline ? ratio(o.outline, o.bg) : null; const ok = t >= 4.5 && (r === null || r >= 3); console.log(ok ? "ok " : "BAD", tag, o.text, "text", t.toFixed(2), r === null ? "" : `ring ${r.toFixed(2)}`); if (!ok) bad.push(tag); };
const one = (page, i) => page.evaluate((i) => { const e = [...document.querySelectorAll('[data-variant="primary"],.course-start')][i]; if (!e) return null; const c = getComputedStyle(e); return { text: e.textContent.trim().slice(0, 20), bg: c.backgroundColor, fg: c.color, outline: c.outlineStyle === "none" ? null : c.outlineColor }; }, i);
for (const vp of [{ width: 390, height: 844, mobile: true }, { width: 1440, height: 900, mobile: false }]) for (const scheme of ["light", "dark"]) {
  const ctx = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, colorScheme: scheme, locale: g.locale, hasTouch: vp.mobile, isMobile: vp.mobile });
  ctx.setDefaultTimeout(170000);
  await ctx.addInitScript(([key]) => localStorage.setItem(key, "true"), [g.introducedKey]);
  const page = await ctx.newPage();
  await page.goto(g.base, { waitUntil: "domcontentloaded" });
  await page.waitForSelector("[data-course-grid], #course-main");
  for (const screen of ["physics", "energy", "learner", "prefs", "board"]) {
    await page.evaluate((h) => { location.hash = h; }, screen); await page.waitForTimeout(2500);
    const n = await page.evaluate(() => document.querySelectorAll('[data-variant="primary"],.course-start').length);
    for (let i = 0; i < Math.min(n, 3); i++) {
      const tag = `${vp.width} ${scheme} ${screen}#${i}`;
      log(tag + " rest", await one(page, i));
      const loc = page.locator('[data-variant="primary"],.course-start').nth(i);
      if (!vp.mobile) { await loc.hover({ timeout: 5000 }).catch(() => {}); await page.waitForTimeout(250); log(tag + " hover", await one(page, i)); await page.mouse.move(0, 0); }
      await loc.focus().catch(() => {}); await page.keyboard.press("Shift+Tab"); await page.keyboard.press("Tab"); await page.waitForTimeout(200); log(tag + " focus", await one(page, i));
    }
  }
  await ctx.close();
}
console.log("BAD", bad.length, bad.join("; "));
await browser.close();
