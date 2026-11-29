import { awaitBeacon, dismissIntroduction, session, chromium, url } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const grid = page.getByRole("tabpanel", { name: "Grid", exact: true });
console.log(await grid.locator("canvas").first().boundingBox(), await grid.boundingBox(), await page.locator('[data-window-id="sourcing-grid"]').first().boundingBox().catch(() => null));
await browser.close();
