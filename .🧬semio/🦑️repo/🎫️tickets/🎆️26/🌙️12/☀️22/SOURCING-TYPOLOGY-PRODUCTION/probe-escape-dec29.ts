/** ⎋ Which state keeps Escape from closing the palette: after an open file chooser, with the Command panel open. usage: SOURCING_URL=… CASE=chooser|command|none bun probe-escape-dec29.ts */
import { chromium, launch, boot, faults } from "./probe-kit-dec26.ts";
const browser = await chromium.launch();
const { page } = await launch({ locale: "en-GB", width: 1500, height: 900 }, browser);
await boot(page);
const which = process.env.CASE ?? "none";
if (which === "chooser") { page.once("filechooser", () => console.log("chooser opened")); await page.getByRole("button", { name: /^Open File/u }).first().click(); }
if (which === "command") await page.getByRole("button", { name: /^Command/u }).first().click();
await page.waitForTimeout(1500);
for (let round = 0; round < 2; round += 1) {
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("ControlOrMeta+p");
  await page.waitForTimeout(700);
  const read = () => page.evaluate(() => ({ palette: document.querySelectorAll('[id$="ui.search.input"]').length, focus: document.activeElement?.id || document.activeElement?.tagName, dialogs: [...document.querySelectorAll('[role=dialog]')].map(e => `${e.id}:${e.getAttribute("data-state")}`) }));
  console.log(which, round, "opened", JSON.stringify(await read()));
  await page.keyboard.press("Escape");
  await page.waitForTimeout(700);
  console.log(which, round, "escaped", JSON.stringify(await read()));
}
console.log(faults);
await browser.close();
