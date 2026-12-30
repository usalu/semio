import { chromium } from "playwright";
const browser = await chromium.launch({ channel: "chrome" });
const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
const page = await context.newPage();
await page.goto("http://127.0.0.1:60842", { waitUntil: "domcontentloaded" });
await page.getByRole("button", {name: "Apply to graph", exact:true}).waitFor({ timeout:120000 });
await page.getByRole("menuitem", {name: "File", exact:true}).click();
console.log(await page.locator("body").ariaSnapshot());
for await (const line of (await import("node:readline")).createInterface({ input: process.stdin })) {
  try { console.log(await eval(line)); } catch (e) { console.error(e); }
}
await browser.close();
