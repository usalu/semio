import { awaitBeacon, dismissIntroduction, session, chromium, url, commandKit } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const k = commandKit(page, s.settle, s.eventually);
await k.commandForm("setActiveExample", { exampleId: 0 });
await s.settle(8000);
console.log('before', (await s.names(s.pool())).length);
const cdp = await s.context.newCDPSession(page); await cdp.send("Emulation.setCPUThrottlingRate", { rate: 40 });
await page.locator('[id="window:sourcing-pool/sourcing-pool-restock"]').evaluate((e: HTMLElement) => e.click());
console.log(await page.evaluate(() => [...document.querySelectorAll("[id^='framework.panel'],[id^='framework.category']")].map(e => e.id)));

for (let i = 0; i < 12; i++) {
  await s.settle(500);
  console.log(i, (await s.names(s.pool())).length, await page.evaluate(() => [...document.querySelectorAll("[id*='progress'],[id*='ancel'],[aria-label*='ancel'],[id*='operation'],[role=progressbar]")].map(e => `${e.id}|${e.tagName}|${e.getAttribute("aria-label")}|${(e as HTMLElement).innerText?.slice(0, 40)}`)));
}
await page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/probe-cancel.png" });
await browser.close();
