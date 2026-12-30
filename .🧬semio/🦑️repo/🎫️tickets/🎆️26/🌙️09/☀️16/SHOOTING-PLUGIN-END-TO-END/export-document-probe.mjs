/** 📦️ On a returning visit: switches the example, then exports the document from the File menu and as a file from the library, and says what arrives. Usage: bun export-document-probe.mjs <origin> [switch|plain] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, way = "switch"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true })).newPage();
let step = "";
page.on("console", message => { if (["warning", "error"].includes(message.type())) console.log(`   [${step}] ${message.text().slice(0, 240)}`); });
const image = page.locator(".semio-icon-render-host img").first();
const settle = async () => { await image.waitFor({ timeout: 60_000 }); await page.waitForTimeout(4_000); };
await page.goto(origin); await settle();
await page.reload(); await settle();
if (way === "switch") {
  step = "switch";
  await page.getByRole("combobox", { name: "Example", exact: true }).click();
  await page.getByRole("option").nth(1).click();
  await page.waitForTimeout(6_000);
}
const file = async (name, act) => {
  step = name;
  const pending = page.waitForEvent("download", { timeout: 15_000 }).then(async item => `${item.suggestedFilename()} ${(await (await import("node:fs/promises")).stat(await item.path())).size} bytes`, () => "NO FILE");
  await act();
  console.log(`${way}, ${name}:`, await pending, "| notice:", (await page.getByRole("alert").allInnerTexts()).join(" ").replace(/\n+/g, " ").slice(0, 200));
};
const menu = async entry => { await page.getByText("File", { exact: true }).first().click(); await page.getByText(entry, { exact: true }).first().click(); };
await file("Export Document", () => menu("Export Document"));
await page.keyboard.press("Escape");
await menu("Documents in this browser…");
await file("Save as file", () => page.locator("[data-semio-document-library]").getByText("Save as file", { exact: true }).first().click());
await file("Duplicate", () => page.locator("[data-semio-document-library]").getByText("Duplicate", { exact: true }).first().click()).catch(() => {});
console.log("documents listed:", await page.locator("[data-semio-document-id]").count());
await browser.close();
