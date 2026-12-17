/** 🎞️ Records the procedural guest trace (`?semio-guest-trace=1`) while the default example converges and writes it to generated/guest-trace.json; usage: bun g3d-guest-trace.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
import { writeFileSync } from "node:fs";
const seconds = Number(process.argv[2] ?? "20");
const browser = await chromium.launch();
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto("http://127.0.0.1:6018/?semio-guest-trace=1");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
await page.waitForTimeout(seconds * 1000);
const trace = await page.evaluate(async () => { const take = (globalThis as any).__semioGuestTraceTake; return take ? await take("procedural#1").catch((e: unknown) => String(e)) : "no __semioGuestTraceTake"; });
writeFileSync(new URL("./🗑️generated/guest-trace.json", import.meta.url), JSON.stringify(trace));
console.log(typeof trace, JSON.stringify(trace).length, JSON.stringify(trace).slice(0, 600));
await browser.close();
