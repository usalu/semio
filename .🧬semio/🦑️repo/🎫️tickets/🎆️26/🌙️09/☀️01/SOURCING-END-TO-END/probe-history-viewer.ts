import { awaitBeacon, dismissIntroduction, chromium, session, url } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url);
await awaitBeacon(page, Date.now() + 300000);
await dismissIntroduction(page);
await s.settle(3000);
await page.locator("[id='framework.panel.history']").click();
for (const k of ["KVH C24 100×200","Steel IPE 200"]) { await s.rowIn(s.pool(), k).getByRole("button", { name: "Increase Curated", exact: true }).click(); await s.settle(800); }

await s.settle(5000);
console.log(await page.evaluate(() => [...document.querySelectorAll("[id]")].map(e=>e.id).filter(i=>/engagement|filter|action\.|history\.actions|roles/.test(i)).slice(0,60)));
console.log("BAR", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id*='utilityBar']")].map(e=>e.id+"|"+(e as HTMLElement).innerText.replace(/\s+/g," ").slice(0,60)))));
await page.locator("[id='framework.window.sourcingPool.utilityBar.unfold']").click();
await s.settle(1000);
console.log("BAR2", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id*='utilityBar']")].map(e=>e.id+"|"+(e as HTMLElement).innerText.replace(/\s+/g," ").slice(0,60)))));
console.log("ACT", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id^='action.']")].map(e=>e.id))));
await browser.close();
