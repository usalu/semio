/** 📏️ A wall's base offset typed three times running in a project with the given length unit: is each value written? usage: BASE=url bun repro-unit-field-1228.mjs <folder> [Metres|Millimetres|"Feet and inches"] */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, unit = "Millimetres"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6348/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true }), driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(15000);
await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
const stored = async () => JSON.parse((await driver.download("w.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString()).walls["w-south"].base_offset;
await driver.properties(); await driver.node("bim-properties.length_unit.input").click(); await page.getByRole("option", { name: unit, exact: true }).first().click(); await page.waitForTimeout(3000);
await page.mouse.click(...(await driver.within("world", 0.45, 0.62))); await page.waitForTimeout(2500); await driver.properties(); await page.waitForTimeout(2500);
let held = await stored(), failed = 0;
for (const text of unit === "Feet and inches" ? ["1'", "2'", "3'"] : unit === "Millimetres" ? ["300", "600", "900"] : ["0.3", "0.6", "0.9"]) {
  const field = driver.node("bim-properties.base_offset.input"); await field.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(text); await page.keyboard.press("Tab"); await page.waitForTimeout(6000);
  const now = await stored(), holds = now !== held; failed += holds ? 0 : 1; console.log(`${unit}: typed ${text}, stored ${held} -> ${now} ${holds ? "ok" : "FAILED, not written"}; field shows ${JSON.stringify(await field.inputValue())}`); held = now;
}
await browser.close();
process.exit(failed ? 1 : 0);
