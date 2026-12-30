/** 📋️ Copy from the viewer's Command panel, then the Editor button: which state swallows the click. usage: SOURCING_URL=… CASE=copy|panel|none bun probe-viewer-copy-dec29.ts */
import { chromium, launch, boot, faults } from "./probe-kit-dec26.ts";
const browser = await chromium.launch();
const { page, context } = await launch({ locale: "en-GB", width: 1500, height: 900 }, browser);
await context.grantPermissions(["clipboard-read", "clipboard-write"]);
await boot(page);
const which = process.env.CASE ?? "none";
await page.getByRole("button", { name: /^Viewer/u }).first().click();
await page.waitForTimeout(4000);
await page.locator("tbody tr[data-row-id]").first().focus();
if (which === "key") await page.keyboard.press("ControlOrMeta+c");
if (which === "panel" || which === "copy") {
  await page.locator('[id="framework.category.command"], [id="framework.panel.command"]').first().click({ timeout: 4000 }).catch(() => page.getByRole("button", { name: "Command", exact: true }).first().click());
  await page.waitForTimeout(800);
  console.log((await page.evaluate(() => [...document.querySelectorAll("[id]")].map(e => e.id).filter(id => /command/iu.test(id)))).slice(0, 40).join(" "));
}
if (which === "copy") {
  await page.locator('[id="command.category.edit"]').first().click();
  await page.waitForTimeout(700);
  console.log((await page.evaluate(() => [...document.querySelectorAll('[id^="command."]')].map(e => `${e.id}|${e.getAttribute("role")}`))).join(" "));
  const row = page.locator('[id^="command."][id$=".copy"]').first();
  console.log("copy rows", await row.count());
  await row.click({ timeout: 4000 }).catch(error => console.log(String(error).slice(0, 80)));
}
await page.waitForTimeout(1500);
const before = await page.evaluate(() => ({ focus: document.activeElement?.id, busy: [...document.querySelectorAll("[aria-disabled=true],[disabled]")].map(e => e.id).filter(Boolean).slice(0, 12) }));
console.log(which, JSON.stringify(before));
await page.getByRole("button", { name: /^Editor/u }).first().click();
await page.waitForTimeout(5000);
console.log(which, "editor shown", await page.getByRole("button", { name: /Restock From Catalogue/u }).count(), JSON.stringify(faults));
await page.screenshot({ path: `/Users/ueli/t/s26-work/viewer-${which}.png` });
await browser.close();
