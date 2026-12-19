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
const log = (tag, o) => { if (!o) return; const t = ratio(o.fg, o.bg); const r = o.outline ? ratio(o.outline, o.bg) : null; const ok = t >= 4.5 && (r === null || r >= 3); console.log(ok ? "ok " : "BAD", tag, o.text, "text", t.toFixed(2), r === null ? "" : `ring ${r.toFixed(2)}`); if (!ok) bad.push(tag); };
for (const vp of [{ width: 390, height: 844, mobile: true }, { width: 1440, height: 900, mobile: false }]) for (const scheme of ["light", "dark"]) {
  const ctx = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, colorScheme: scheme, locale: g.locale, hasTouch: vp.mobile, isMobile: vp.mobile });
  ctx.setDefaultTimeout(60000);
  const page = await ctx.newPage();
  await page.goto(g.base, { waitUntil: "domcontentloaded" });
  const prim = '[data-slot="introduction-coachmark"] button[data-kind="primary"]';
  const intro = await page.waitForSelector(g.intro.callout, { timeout: 90000 }).catch(() => null);
  const tag = `${vp.width} ${scheme}`;
  if (intro) {
    let contrast = 0;
    for (let step = 1; step <= g.intro.steps; step++) {
      await page.waitForTimeout(1200);
      const btn = page.locator(`${g.intro.callout} button`).filter({ hasText: new RegExp(g.intro.next) }).first();
      if (!(await btn.count())) break;
      contrast += (await page.evaluate(audit, g)).contrastCount;
      log(`${tag} intro${step} rest`, await read(page, prim));
      if (!vp.mobile) { await btn.hover(); await page.waitForTimeout(250); log(`${tag} intro${step} hover`, await read(page, prim)); await page.mouse.down(); await page.waitForTimeout(250); log(`${tag} intro${step} active`, await read(page, prim)); await page.mouse.up(); }
      await btn.focus(); await page.keyboard.press("Shift+Tab"); await page.keyboard.press("Tab"); await page.waitForTimeout(250); log(`${tag} intro${step} focus`, await read(page, `${prim}:focus-visible`));
      await btn.click();
    }
    console.log(tag, "intro contrast findings", contrast);
  } else console.log(tag, "no intro");
  await ctx.close();
}
console.log("BAD states:", bad.length, bad.join("; "));
await browser.close();
