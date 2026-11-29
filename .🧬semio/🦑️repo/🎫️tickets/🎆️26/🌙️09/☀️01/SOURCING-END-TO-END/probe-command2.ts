import { chromium, awaitBeacon, dismissIntroduction, url } from "./journey-kit.ts";
import { clickCommandRow } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
const lang = process.argv[2] ?? "en";
const browser = await chromium.launch();
const page = await (await browser.newContext({ locale: lang === "en" ? "en-US" : "de-DE", viewport: { width: 1800, height: 1100 } })).newPage();
page.on("console", m => { if (/error|reject|not a/i.test(m.text())) console.log("CONSOLE", m.text().slice(0, 300)); });
await page.goto(url);
await awaitBeacon(page, Date.now() + 300_000);
await dismissIntroduction(page);
await page.waitForTimeout(3000);
const dump = (sel: string) => page.evaluate(s => [...document.querySelectorAll(s)].map(e => `${e.id}|${e.tagName}|${e.getAttribute("role")}|${(e as HTMLElement).innerText.replace(/\s+/g, " ").slice(0, 40)}|${e.getAttribute("aria-label") ?? ""}|${e.getAttribute("tabindex")}`), sel);
for (const verb of ["curationSetCount", "setActiveExample", "stockFromCatalogue", "exportArtifactDocument"]) {
  const back = await page.evaluate(() => [...document.querySelectorAll("[id^='command.category.']")].map(e => e.id + "|" + e.tagName + "|" + e.getAttribute("aria-label") + "|" + e.getAttribute("title")));
  console.log("BACKS", back);
  await page.locator("[id='command.category.list']").click().catch(() => console.log("no list btn"));
  await page.waitForTimeout(600);
  console.log(verb, await clickCommandRow(page, verb));
  await page.waitForTimeout(1500);
  console.log(await dump("[id^='command-'],[id*='.arg.'],[id$='.execute'],[id*='.form']"));
  await page.screenshot({ path: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/probe-command2-${lang}-${verb}.png` });
}
console.log("focus order", await page.evaluate(() => document.activeElement?.id));
await browser.close();
