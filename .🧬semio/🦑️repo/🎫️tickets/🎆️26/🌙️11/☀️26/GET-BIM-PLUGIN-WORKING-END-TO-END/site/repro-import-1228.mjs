/** 📥️ An example exported as JSON and imported again unchanged: does it load, and does the editor keep working? usage: BASE=url bun repro-import-1228.mjs <folder> [Family House] */
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, example = "Family House"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
page.on("console", (line) => line.type() === "error" && console.log(`console ${line.text().slice(0, 400)}`));
const driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(15000);
try {
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
  if (example !== "Demo House") { await page.getByRole("combobox").filter({ hasText: /Demo House/u }).first().click(); await page.getByRole("option", { name: example, exact: true }).first().click(); await page.waitForTimeout(15000); }
  const file = await driver.download("house.json", () => driver.action("plan", "exportModel", { format: "json" }));
  const walls = Object.keys(JSON.parse(file.toString()).walls).length; console.log(`${example}: exported JSON ${file.length} bytes, ${walls} walls`);
  const changed = JSON.parse(file.toString()); changed.project = { ...changed.project, name: "Imported copy" }; writeFileSync(`${out}/again.json`, JSON.stringify(changed));
  await driver.chooseFile(`${out}/again.json`, async () => { await driver.command("importModel"); await page.waitForTimeout(800); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
  await page.waitForTimeout(20000); await page.screenshot({ path: `${out}/imported.png` });
  console.log(`page says: ${JSON.stringify((await page.evaluate(() => document.body.innerText)).split("\n").filter((l) => /exceed|fail|could not|maximum|Imported copy/i.test(l)).slice(0, 5))}`);
  await driver.idle(); const after = JSON.parse((await driver.download("after.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString());
  console.log(`after import: project "${after.project?.name}", ${Object.keys(after.walls).length} walls`);
  await page.screenshot({ path: `${out}/after.png` });
  await page.reload(); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(12000); await page.screenshot({ path: `${out}/reloaded.png` });
  const cold = JSON.parse((await driver.download("cold.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString());
  console.log(`after reload: project "${cold.project?.name}", ${Object.keys(cold.walls).length} walls`);
} catch (error) { console.log(`stopped: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/stopped.png` }); }
await browser.close();
