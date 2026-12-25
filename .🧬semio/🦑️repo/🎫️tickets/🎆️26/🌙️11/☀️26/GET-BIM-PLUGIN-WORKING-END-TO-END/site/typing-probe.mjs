/** ⌨️ What the plan's entry field holds after each key of a typed point, with and without a space after the comma. usage from the repository root: bun typing-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [url, out] = process.argv.slice(2), folder = resolve(out);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" })).newPage();
page.setDefaultTimeout(6000);
const driver = createDriver(page, url, folder, "en"), wait = (ms) => page.waitForTimeout(ms);
try {
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 60000 }); await wait(6000);
  for (const [index, text] of ["7,3", "7, 3"].entries()) {
    await driver.focus("plan"); await driver.arm("c"); await wait(500);
    const field = page.locator('[data-slot="window-search-body"] input:visible').first();
    if (!(await field.isVisible().catch(() => false))) { await driver.byId("framework.window.bimEditPlan.search.toggle").click(); await wait(800); }
    await field.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.press("Backspace"); await wait(500);
    const held = [];
    for (const key of text) { await page.keyboard.type(key); await wait(300); held.push(`${JSON.stringify(key)}→${JSON.stringify(await field.inputValue().catch(() => "field gone"))}`); }
    console.log(`typing ${JSON.stringify(text)}: ${held.join("  ")}`);
    await page.screenshot({ path: join(folder, `typed-${index}.png`) });
    await page.keyboard.press("Escape"); await wait(500);
  }
} catch (error) { console.log(`stopped: ${String(error.message).split("\n")[0]}`); }
await browser.close();
