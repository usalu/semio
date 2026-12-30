/** 🔄️ Imports a model, exports the document and opens that file in a fresh browser through every entry of the File menu that takes one. Usage: bun archive-probe.mjs <origin> <model file> <output folder> */
import { join } from "node:path";
import { stat } from "node:fs/promises";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, model, out] = process.argv.slice(2), mod = process.platform === "darwin" ? "Meta" : "Control";
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const fresh = async file => {
  const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true })).newPage();
  await page.addInitScript(() => { delete window.showSaveFilePicker; delete window.showOpenFilePicker; });
  page.on("console", message => { if (["warning", "error"].includes(message.type())) console.log("  ", message.text().slice(0, 260)); });
  page.on("filechooser", chooser => chooser.setFiles(file));
  await page.goto(origin);
  await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(3_000);
  return page;
};
const menu = async (page, entry) => { await page.getByText("File", { exact: true }).first().click(); await page.getByText(entry, { exact: true }).first().click(); };
const picture = page => page.locator(".semio-icon-render-host img").first().getAttribute("src");
const first = await fresh(model);
await first.keyboard.press(`${mod}+i`);
await first.waitForTimeout(6_000);
const pending = first.waitForEvent("download", { timeout: 20_000 });
await menu(first, "Export Document");
const item = await pending, archive = join(out, item.suggestedFilename()), wanted = await picture(first);
await item.saveAs(archive);
console.log("exported", item.suggestedFilename(), (await stat(archive)).size, "bytes");
await first.keyboard.press("Escape");
await menu(first, "Documents in this browser…");
const saving = first.waitForEvent("download", { timeout: 20_000 });
await first.locator("[data-semio-document-library]").getByText("Save as file", { exact: true }).first().click();
const saved = await saving, whole = join(out, saved.suggestedFilename());
await saved.saveAs(whole);
console.log("saved", saved.suggestedFilename(), (await stat(whole)).size, "bytes");
for (const [entry, file] of [["Import Document…", archive], ["Open file…", whole], ["Open file…", archive]]) {
  const page = await fresh(file);
  await menu(page, entry);
  await page.waitForTimeout(8_000);
  const now = await picture(page).catch(() => null);
  console.log(`${entry} ${file.split(".").pop()}:`, now === wanted ? "same drawing" : "other or none", "| library open:", await page.locator("[data-semio-document-library]").count(), "| notice:", (await page.getByRole("alert").allInnerTexts()).join(" ").replace(/\n+/g, " ").slice(0, 200));
  await page.context().close();
}
await browser.close();
