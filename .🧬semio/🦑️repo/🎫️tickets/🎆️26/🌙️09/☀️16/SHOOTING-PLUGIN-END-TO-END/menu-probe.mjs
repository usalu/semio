/** 📜️ Prints every entry of every menu of the published editor. Usage: bun menu-probe.mjs <origin> [locale] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, locale = "en-US"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const page = await (await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } })).newPage();
await page.goto(origin);
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(1_500);
for (const name of locale.startsWith("de") ? ["Datei", "Bearbeiten", "Ansicht", "Aktionen", "Fenster", "Hilfe"] : ["File", "Edit", "View", "Actions", "Window", "Help"]) {
  await page.getByText(name, { exact: true }).first().click();
  await page.waitForTimeout(500);
  console.log(`${name}:`, (await page.locator("[role=menu]").allInnerTexts()).join(" || ").replace(/\n+/g, " | "));
  await page.keyboard.press("Escape");
  await page.waitForTimeout(300);
}
await browser.close();
