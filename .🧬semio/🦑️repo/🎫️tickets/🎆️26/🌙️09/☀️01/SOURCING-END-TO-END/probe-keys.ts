import { awaitBeacon, dismissIntroduction, session, chromium, url } from "./journey-kit.ts";
const lang = (process.argv[2] ?? "en") as "en" | "de";
const browser = await chromium.launch();
const s = await session(browser, lang);
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const active = () => page.evaluate(() => { const e = document.activeElement as HTMLElement | null; return e ? `${e.id}|${e.getAttribute("role")}|${e.innerText?.replace(/\s+/g, " ").slice(0, 30)}` : "none"; });
await page.locator('[id="framework.category.command"]').focus();
console.log("focus", await active());
await page.keyboard.press("Enter"); await s.settle(1000);
console.log("after Enter", await active(), await page.locator('[id="command.category.document"]').isVisible());

await page.locator('[id="command.category.document"]').click(); await s.settle(800);
const first = page.locator('[id^="command.app"][role=treeitem]').first();
await first.focus(); console.log("focused", await active());
for (const key of ["ArrowDown", "ArrowDown", "ArrowUp", "End", "Home"]) { await page.keyboard.press(key); await s.settle(300); console.log(key, await active()); }
await page.keyboard.press("ArrowDown"); await s.settle(300);
await page.keyboard.press("Enter"); await s.settle(1500);
console.log("enter", await active(), s.faults);
await page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/probe-keys.png" });
await browser.close();
