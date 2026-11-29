import { chromium, awaitBeacon, dismissIntroduction, url } from "./journey-kit.ts";
const lang = process.argv[2] ?? "en";
const browser = await chromium.launch();
const page = await (await browser.newContext({ locale: lang === "en" ? "en-US" : "de-DE", viewport: { width: 1800, height: 1100 } })).newPage();
await page.goto(url);
console.log(await awaitBeacon(page, Date.now() + 300_000));
await dismissIntroduction(page);
await page.waitForTimeout(3000);
const dump = (sel: string) => page.evaluate(s => [...document.querySelectorAll(s)].map(e => `${e.id}|${e.tagName}|${e.getAttribute("role")}|${(e as HTMLElement).innerText.replace(/\s+/g, " ").slice(0, 40)}|${e.getAttribute("aria-label") ?? ""}`), sel);
console.log("FOOTER", await dump("[id^='framework.panel'],[id^='framework.category']"));
await page.locator("[id='framework.category.command']").click().catch(e => console.log("no cat", String(e).slice(0, 100)));
await page.waitForTimeout(1500);
console.log("AFTER CAT", await dump("[id^='command.'],[id*='category']"));
for (const c of ["document", "transfer"]) {
  await page.locator(`[id^='command.category.${c}']`).first().click().catch(e => console.log("no", c));
  await page.waitForTimeout(1000);
  console.log(c, await dump("[id^='command.']"));
}
await page.screenshot({ path: `🗑️generated/probe-command-${lang}.png` });
await browser.close();
