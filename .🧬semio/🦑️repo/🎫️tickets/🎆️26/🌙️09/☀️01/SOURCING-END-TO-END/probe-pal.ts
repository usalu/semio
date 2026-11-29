import { awaitBeacon, dismissIntroduction, session, chromium, url } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
await page.locator("body").click({ position: { x: 5, y: 5 } }); await page.keyboard.press("ControlOrMeta+p"); await s.settle(800);
await page.locator('[id$="ui.search.input"]').fill("stock"); await s.settle(800);
console.log(await page.getByRole("option").evaluateAll(es => es.map(e => `${e.id}|${e.getAttribute("aria-description")}|${(e as HTMLElement).innerText.replace(/\s+/g," ").slice(0,200)}`)));

await page.locator('[id="command.category.document"]').click(); await s.settle(600);
console.log(await page.locator('[id^="command.app"][role=treeitem]').evaluateAll(es => es.map(e => `${e.id.slice(-30)}|${e.getAttribute("aria-description")}|${e.getAttribute("title")}|${(e as HTMLElement).innerText.replace(/\s+/g," ").slice(0,120)}`)));
await browser.close();
