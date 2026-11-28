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
await s.context.grantPermissions(["clipboard-read","clipboard-write"]);
await s.rowIn(s.pool(), "KVH C24 100×200").locator("td").nth(1).click();
await page.locator("[id='framework.window.sourcingPool.engagement.toggle']").click();
await s.settle(1000);
console.log(await page.evaluate(() => [...document.querySelectorAll("[id^='action.']")].map(e=>e.id+" | "+(e as HTMLElement).innerText.replace(/\s+/g," ").slice(0,40))));
await page.locator("[id='action.copy']").click();
await s.settle(1000);
console.log("CLIP", JSON.stringify(await page.evaluate(() => navigator.clipboard.readText().catch(e => "ERR "+e))));
console.log((await page.evaluate(() => document.body.innerText)).match(/.*(opied|kopiert).*/g));
await browser.close();
