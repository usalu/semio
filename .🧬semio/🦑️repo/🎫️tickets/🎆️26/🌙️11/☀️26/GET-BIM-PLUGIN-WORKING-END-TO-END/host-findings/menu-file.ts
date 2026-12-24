/** 🗄️ Runs one File menu entry that asks for a file and keeps screenshots. Usage (repo root): `bun <this file> <origin> <entry> <file> <out>` */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "../bim-editor-driver.ts";
const [url, entry, file, out] = process.argv.slice(2) as [string, string, string, string];
await mkdir(out, { recursive: true });
const { browser, page, errors } = await launchEditorPage();
page.on("console", (line) => {
  if (!line.text().includes("could not take")) return;
  void Promise.all(line.args().map((arg) => arg.evaluate((value) => value instanceof Error ? JSON.stringify({ name: value.name, fault: (value as unknown as { fault?: unknown }).fault }) : String(value)))).then((parts) => console.log(parts.join(" ").slice(0, 900)));
});
const driver = createDriver(page, url, out);
await driver.boot();
await page.getByRole("menuitem", { name: "File", exact: true }).click();
await page.waitForTimeout(600);
const chooser = page.waitForEvent("filechooser", { timeout: 15000 }).catch(() => null);
await page.getByRole("menuitem", { name: new RegExp(entry) }).first().click();
const asked = await chooser;
await page.screenshot({ path: join(out, "clicked.png") });
if (asked) await asked.setFiles(file);
for (const [index, wait] of [1500, 6000].entries()) { await page.waitForTimeout(wait); await page.screenshot({ path: join(out, `after-${index}.png`) }); }
console.log("asked for a file", asked !== null, "page errors", errors);
await browser.close();
