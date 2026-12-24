/** 🏡️ Opens a BIM model file through File > Open File… in the served editor and keeps screenshots. Usage: `repo tools exec --light bun -- <this file> <origin> <file> <out>` */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
const [url, file, out] = process.argv.slice(2) as [string, string, string];
await mkdir(out, { recursive: true });
const { browser, page, errors } = await launchEditorPage();
page.on("console", (line) => { if (/warn|error/.test(line.type())) console.log(line.type(), line.text().slice(0, 400)); });
const driver = createDriver(page, url, out);
await driver.boot();
await page.screenshot({ path: join(out, "01-boot.png") });
const started = Date.now();
await page.getByRole("menuitem", { name: "File", exact: true }).click();
await page.waitForTimeout(400);
const row = page.getByRole("menuitem", { name: /Open File/ }).first();
if (!(await row.isVisible())) await page.getByRole("menuitem", { name: "File", exact: true }).click();
const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 15000 }), row.click()]);
await chooser.setFiles(file);
for (const wait of [1500, 3500, 8000]) { await page.waitForTimeout(wait); await page.screenshot({ path: join(out, `02-open-${Date.now() - started}.png`) }); }
console.log("page errors", errors, "tabs", await page.title());
await browser.close();
