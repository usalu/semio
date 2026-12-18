/** 🎯️ Tabs through a screen and reports every stop whose focus paints no pixel difference, and stops outside the viewport; node focus.mjs <viewport> <hash> [stops] */
import { launch, open, VIEWPORTS, out } from "./lib.mjs";
import { join } from "node:path";
const [vpName = "1280x800", hash = "", stops = "30", scheme = "light"] = process.argv.slice(2);
const browser = await launch();
const { page } = await open(browser, VIEWPORTS.find(v => v[0] === vpName), { reducedMotion: "reduce", scheme });
await page.addInitScript(() => { window.localStorage?.setItem("semio.course.architecture.introduced", "true"); window.localStorage?.setItem("semio.course.architecture.preferences", JSON.stringify({ pets: "off" })); });
await page.goto("http://127.0.0.1:6061/#" + hash, { waitUntil: "domcontentloaded", timeout: 120000 });
await page.waitForSelector("[data-course-grid]", { timeout: 60000 });
await page.waitForTimeout(2500);
await page.mouse.move(0, 0);
const issues = [], seen = new Set();
await page.keyboard.press("Tab");
for (let i = 0; i < Number(stops); i++) {
  const info = await page.evaluate(() => { const e = document.activeElement; if (!e || e === document.body) return null; const r = e.getBoundingClientRect(); return { name: (e.getAttribute("aria-label") || e.textContent || e.tagName).trim().slice(0, 30), tag: e.tagName, x: r.x, y: r.y, w: r.width, h: r.height, vw: innerWidth, vh: innerHeight, key: e.outerHTML.slice(0, 80) }; });
  if (!info) { await page.keyboard.press("Tab"); continue; }
  if (seen.has(info.key + info.x + info.y)) break;
  seen.add(info.key + info.x + info.y);
  const inside = info.w > 0 && info.h > 0 && info.x + info.w > 0 && info.x < info.vw && info.y + info.h > 0 && info.y < info.vh;
  if (!inside) issues.push(`focus stop outside viewport: ${info.name} (${info.tag}) at ${Math.round(info.x)},${Math.round(info.y)} ${Math.round(info.w)}x${Math.round(info.h)}`);
  else {
    const pad = 6, clip = { x: Math.max(0, info.x - pad), y: Math.max(0, info.y - pad), width: Math.min(info.vw - Math.max(0, info.x - pad), info.w + 2 * pad), height: Math.min(info.vh - Math.max(0, info.y - pad), info.h + 2 * pad) };
    const a = await page.screenshot({ clip, timeout: 30000 });
    await page.evaluate(() => document.activeElement.blur());
    await page.waitForTimeout(80);
    const b = await page.screenshot({ clip, timeout: 30000 });
    if (a.equals(b)) { issues.push(`no visible focus: ${info.name} (${info.tag}) ${Math.round(info.w)}x${Math.round(info.h)}`); await page.screenshot({ path: join(out, `nofocus-${vpName}-${hash || "root"}-${i}.png`), clip }); }
    await page.evaluate(([x, y]) => { const e = document.elementFromPoint(x, y); }, [0, 0]);
    await page.keyboard.press("Tab");
    const again = await page.evaluate(() => document.activeElement?.tagName);
    if (again === "BODY") await page.keyboard.press("Tab");
    continue;
  }
  await page.keyboard.press("Tab");
}
console.log(vpName, hash || "root", "stops", seen.size, "\n  " + issues.join("\n  "));
await browser.close();
