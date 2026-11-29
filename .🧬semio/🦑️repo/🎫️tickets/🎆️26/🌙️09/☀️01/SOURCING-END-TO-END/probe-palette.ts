import { chromium, awaitBeacon, dismissIntroduction, url } from "./journey-kit.ts";
const browser = await chromium.launch();
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1800, height: 1100 } })).newPage();
await page.goto(url);
await awaitBeacon(page, Date.now() + 300_000);
await dismissIntroduction(page);
await page.waitForTimeout(3000);
for (const chord of ["Control+k", "Meta+k", "Control+Shift+p"]) {
  await page.keyboard.press(chord); await page.waitForTimeout(800);
  const input = await page.locator("[role=combobox],[cmdk-input],input[type=text]:visible").count();
  console.log(chord, input, await page.evaluate(() => document.activeElement?.tagName + "#" + document.activeElement?.id));
  await page.keyboard.type("checkout"); await page.waitForTimeout(800);
  console.log(await page.getByRole("option").allInnerTexts());
  await page.keyboard.press("Escape");
}
await browser.close();
