/** 🔁 Whether the Editor button still switches back on a second visit to the Viewer, after nothing, after opening the Command panel, after mod+c, after its Copy and after both. usage: SOURCING_URL=… [CASE="role panel chord command both"] [TRIP=0] [CURATE=0] bun probe-viewer-trip-dec29.ts */
import { chromium, launch, boot, faults } from "./probe-kit-dec26.ts";
const browser = await chromium.launch();
for (const which of (process.env.CASE ?? "role panel chord command").split(" ")) {
  const { page, context } = await launch({ locale: "en-GB", width: 1800, height: 1100 }, browser);
  await boot(page);
  const windows = () => page.evaluate(() => [...document.querySelectorAll("[data-window-id]")].map(element => element.getAttribute("data-window-id")).join(" "));
  const role = async (name: string) => { await page.locator(`[id="playground.navbar.roles.${name}"]`).click(); await page.waitForTimeout(9000); };
  if (process.env.CURATE !== "0") for (let turn = 0; turn < 2; turn++) { await page.locator("tbody tr[data-row-id]").first().getByRole("button", { name: /^Increase/u }).click(); await page.waitForTimeout(1500); }
  if (process.env.TRIP !== "0") { await role("viewer"); await role("editor"); console.log(which, "round trip:", await windows()); }
  await role("viewer");
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  if (which !== "role") {
    await page.locator('[id="framework.category.command"]').click();
    await page.locator('[id="command.category.edit"]').click().catch(() => undefined);
    await page.waitForTimeout(1500);
  }
  if (which === "chord" || which === "both") { await page.locator("table[aria-rowcount] tbody tr").first().focus(); await page.keyboard.press("ControlOrMeta+c"); await page.waitForTimeout(2000); }
  if (which === "command" || which === "both") { await page.locator('[id^="command."][id$=".copy"]:not([id^="command.category."])').first().click(); await page.waitForTimeout(2000); }
  await role("editor");
  await page.waitForTimeout(6000);
  console.log(which, "after Editor:", await windows(), "pressed", await page.locator('[id="playground.navbar.roles.editor"]').getAttribute("aria-pressed"));
  await context.close();
}
console.log(faults.filter(line => !/preload|404/u.test(line)).slice(-8));
await browser.close();
