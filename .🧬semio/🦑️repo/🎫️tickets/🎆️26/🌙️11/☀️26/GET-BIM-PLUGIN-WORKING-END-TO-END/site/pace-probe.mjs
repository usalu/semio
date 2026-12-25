/** ⏱️ Does the notice about a changed document depend on the gap between the keys of a typed point, and are the walls stored? usage from the repository root: bun pace-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { readHouse } from "./ifc-walls.mjs";

const [url, out] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const way of [0, 10, 30, 80, 0]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
  await context.addInitScript(() => { window.noticed = 0; new MutationObserver(() => { if (/changed while/u.test(document.body?.innerText ?? "")) window.noticed += 1; }).observe(document, { subtree: true, childList: true, characterData: true }); });
  const page = await context.newPage(), driver = createDriver(page, url, folder, "en"), seen = []; page.setDefaultTimeout(10000);
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
  await driver.focus("plan"); await driver.arm("w"); await page.waitForTimeout(1500);
  const raw = page.keyboard.type.bind(page.keyboard); page.keyboard.type = (text) => raw(text, { delay: way });
  for (const [index, point] of ["0,-3", "4<0", "2<90", "4<180"].entries()) {
    await page.evaluate(() => { window.noticed = 0; });
    await driver.enter(point); await page.waitForTimeout(2500);
    seen.push(`${index + 1}:${(await page.evaluate(() => window.noticed)) ? "notice" : "-"}`);
    await page.getByRole("button", { name: "Close", exact: true }).first().click({ timeout: 800 }).catch(() => {});
  }
  page.keyboard.type = raw;
  await driver.idle();
  const house = readHouse((await driver.download(`walls-${way}.ifc`, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8"));
  console.log(`gap ${way} ms: ${seen.join(" ")}, ${Object.keys(house.walls).length - 4} of 3 walls stored`);
  await context.close();
}
await browser.close();
