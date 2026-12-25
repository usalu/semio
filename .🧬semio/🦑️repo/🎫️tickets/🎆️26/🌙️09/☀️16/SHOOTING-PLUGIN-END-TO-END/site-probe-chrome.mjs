/** 🧭️ Lists what a visitor of the served Shooting site can reach: menus, palette, settings and, on a phone, the tab strip and an import. Usage (repo root): bun <this file> <origin> <model.glb> <shot folder> */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const [origin, model, shots] = process.argv.slice(2);
await mkdir(shots, { recursive: true });
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
const logs = [];
const boot = async options => {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, ...options });
  const page = await context.newPage();
  page.on("console", message => { if (["error", "warning"].includes(message.type()) && !/GL Driver|dropped action|refused: undeclared/.test(message.text())) logs.push(`${message.type()} ${message.text().slice(0, 300)}`); });
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => !document.getElementById("semio-boot") && document.documentElement.hasAttribute("data-semio-os-ready") && document.querySelector("#root [data-ui-node-id]"), null, { timeout: 180_000 });
  const skip = page.getByRole("button", { name: /^(Skip|Überspringen)$/ }).first();
  if (await skip.isVisible()) await skip.click();
  await page.waitForTimeout(3000);
  return page;
};
for (let start = 0; start < 3; start++) (await boot({ viewport: { width: 1600, height: 1000 } })).context().close();
console.log("logs of three fresh starts", logs.splice(0));
const page = await boot({ viewport: { width: 1600, height: 1000 } });
for (const menu of ["File", "Edit", "View", "Actions", "Window", "Help"]) {
  await page.getByText(menu, { exact: true }).first().click();
  await page.waitForTimeout(500);
  console.log(menu, (await page.getByRole("menuitem").allInnerTexts()).map(text => text.replace(/\n/g, " ")).join(" | "));
  await page.keyboard.press("Escape");
}
await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
await page.waitForTimeout(500);
console.log("palette", (await page.getByRole("option").allInnerTexts()).map(text => text.split("\n")[0]).join(" | "));
await page.keyboard.press("Escape");
for (const tab of ["framework.settings", "framework.category.display"]) {
  await page.locator(`[id="${tab}"]`).first().click();
  await page.waitForTimeout(800);
  await page.screenshot({ path: join(shots, `${tab}.png`) });
}
console.log("links", await page.locator("a[href]").evaluateAll(all => all.map(node => node.getAttribute("href"))));
const phone = await boot({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
await phone.getByRole("button", { name: "Panel", exact: true }).tap();
await phone.waitForTimeout(1000);
console.log("phone tabs", await phone.getByRole("tab").evaluateAll(all => all.map(node => `${node.textContent.trim()}@${Math.round(node.getBoundingClientRect().x)}`)));
await phone.screenshot({ path: join(shots, "phone-panel.png") });
await phone.locator('[id="framework.panel.catalogue"]').first().tap();
const chooser = phone.waitForEvent("filechooser");
await phone.getByRole("treeitem", { name: /Import 3D model/ }).first().tap();
await (await chooser).setFiles(model);
await phone.waitForTimeout(5000);
console.log("phone panel open after import", await phone.locator('[data-panel="mobilePanel"]').count());
await phone.screenshot({ path: join(shots, "phone-imported.png") });
console.log("later logs", logs);
await browser.close();
