import { launch, open, VIEWPORTS, out } from "./lib.mjs";
import { join } from "node:path";
const [vpName = "390x844", steps = "1"] = process.argv.slice(2);
const browser = await launch();
const { page } = await open(browser, VIEWPORTS.find(v => v[0] === vpName), {});
await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded", timeout: 120000 });
const box = '[data-slot="introduction-info-box"]';
await page.waitForSelector(box, { timeout: 90000 });
for (let i = 1; i <= Number(steps); i++) { await page.waitForTimeout(2500); if (i < Number(steps)) await page.locator(`${box} button`).filter({ hasText: /Weiter|Next/ }).first().click(); }
await page.waitForTimeout(3000);
console.log(JSON.stringify(await page.evaluate(b => { const e = document.querySelector(b); const chain = []; for (let p = e; p && p !== document.body; p = p.parentElement) { const s = getComputedStyle(p); chain.push([p.tagName, (p.getAttribute("data-slot") || p.className.toString().slice(0, 60)), Object.keys(p.dataset).filter(k => /intro/i.test(k)).join(","), s.opacity, s.filter, s.zIndex, s.position].join(" | ")); } return chain; }, box), null, 1));
await page.screenshot({ path: join(out, `introdom-${vpName}-${steps}.png`) });
await browser.close();
