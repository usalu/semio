import { createRequire } from "node:module";
import { join } from "node:path";
const root="/Users/ueli/Documents/semio";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${root}/node_modules/`);
const browser = await require("playwright-core").chromium.launch({ channel: "chromium" });
for (const scheme of ["light","dark"]) {
const ctx = await browser.newContext({ viewport:{width:390,height:844}, colorScheme: scheme, locale:"de-DE" });
const page = await ctx.newPage();
await page.goto("http://127.0.0.1:6061/", {waitUntil:"domcontentloaded"});
await page.waitForSelector('[data-slot="introduction-info-box"],[data-slot="introduction-coachmark"]', { timeout: 100000 });
await page.waitForTimeout(1500);
console.log(scheme, JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[data-slot^="introduction"] button')].map(b=>{const s=getComputedStyle(b);return [b.textContent.trim(),s.color,s.backgroundColor,s.backgroundImage.slice(0,80),b.className.slice(0,160)]})),null,1));
await ctx.close();
}
await browser.close();
