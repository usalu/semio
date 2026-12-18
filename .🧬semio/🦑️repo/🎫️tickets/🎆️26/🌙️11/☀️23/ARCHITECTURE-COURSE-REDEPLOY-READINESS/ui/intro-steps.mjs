/** 👋️ Walks the first-visit introduction step by step and prints where its box lies; node intro-steps.mjs <viewport> [tag] — env LOCALE SCHEME */
import { launch, open, VIEWPORTS, out } from "./lib.mjs";
import { join } from "node:path";
const [vpName = "390x844", tag = "introsteps"] = process.argv.slice(2);
const browser = await launch();
const { page } = await open(browser, VIEWPORTS.find(v => v[0] === vpName), { locale: process.env.LOCALE, scheme: process.env.SCHEME });
await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded", timeout: 120000 });
const box = '[data-slot="introduction-info-box"]';
await page.waitForSelector(box, { timeout: 90000 });
for (let i = 1; i <= 9; i++) {
  await page.waitForTimeout(2500);
  const r = await page.evaluate(b => { const e = document.querySelector(b); if (!e) return null; const r = e.getBoundingClientRect(); const t = e.querySelector("[data-slot=introduction-info-box-title]")?.textContent; return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height), vw: innerWidth, vh: innerHeight, title: t, opacity: getComputedStyle(e).opacity }; }, box);
  console.log(i, JSON.stringify(r));
  await page.screenshot({ path: join(out, `${tag}-${vpName}-${i}.png`) });
  if (!r) break;
  const next = page.locator(`${box} button`).filter({ hasText: /Weiter|Next|Fertig|Done/ }).first();
  await next.click();
}
await browser.close();
