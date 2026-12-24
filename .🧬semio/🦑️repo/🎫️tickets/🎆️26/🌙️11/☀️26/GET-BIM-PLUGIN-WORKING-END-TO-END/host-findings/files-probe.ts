/** 🗃️ Opens a model file, lists the File menu and saves the document, keeping the download. Usage (repo root): `bun <this file> <origin> <file> <out>` */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "../bim-editor-driver.ts";
const [url, file, out] = process.argv.slice(2) as [string, string, string];
await mkdir(out, { recursive: true });
const { browser, page, errors } = await launchEditorPage();
const driver = createDriver(page, url, out);
await driver.boot();
const menu = () => page.getByRole("menuitem", { name: "File", exact: true }).click();
const rows = async () => (await page.getByRole("menuitem").allInnerTexts()).map((text) => text.replaceAll("\n", " "));
await menu();
await page.waitForTimeout(600);
console.log("file menu", await rows());
const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: /Open File/ }).first().click()]);
await chooser.setFiles(file);
await page.waitForTimeout(8000);
await page.screenshot({ path: join(out, "opened.png") });
await menu();
await page.waitForTimeout(600);
console.log("file menu after open", await rows());
const save = page.getByRole("menuitem", { name: /^Save/ }).first();
if (await save.isVisible()) {
  const download = page.waitForEvent("download", { timeout: 20000 }).catch(() => null);
  await save.click();
  const saved = await download;
  if (saved) await saved.saveAs(join(out, saved.suggestedFilename()));
  console.log("saved", saved?.suggestedFilename() ?? "no download");
  await page.waitForTimeout(3000);
  await page.screenshot({ path: join(out, "saved.png") });
}
console.log("page errors", errors);
await browser.close();
