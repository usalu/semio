import { assert, awaitBeacon, dismissIntroduction, session, chromium, url, commandKit } from "./journey-kit.ts";
const lang = (process.argv[2] ?? "en") as "en" | "de";
const browser = await chromium.launch();
const s = await session(browser, lang);
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
await page.locator('[id="framework.category.command"]').click();
await s.settle(800);
for (const c of ["document", "transfer"]) {
  await page.locator(`[id="command.category.${c}"]`).click(); await s.settle(600);
  console.log(c, await page.evaluate(() => [...document.querySelectorAll('[id^="command.app"][role=treeitem]')].filter(e => !e.id.includes(".arg.")).map(e => ({ id: e.id.replace(/^.*#editor\./, ""), tabindex: e.getAttribute("tabindex"), title: e.getAttribute("title"), desc: e.getAttribute("aria-description"), label: e.getAttribute("aria-label"), text: (e as HTMLElement).innerText, inner: [...e.querySelectorAll("[title],[aria-description]")].map(x => x.getAttribute("title") + "|" + x.getAttribute("aria-description")) }))));
}
// keyboard
await page.locator('[id="framework.category.command"]').focus();
console.log("focus", await page.evaluate(() => document.activeElement?.id));
await browser.close();
