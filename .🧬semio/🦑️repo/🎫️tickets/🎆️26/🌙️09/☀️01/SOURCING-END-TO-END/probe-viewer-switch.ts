import { awaitBeacon, dismissIntroduction, chromium, session, url } from "./journey-kit.ts";
/** 🧪️ Role switch probe: viewer -> editor with and without a viewer copy; prints every console fault. Run from the workspace root. */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
const roleButton = (role: string) => page.locator(`[id='playground.navbar.roles.${role}']`);
await page.goto(url);
await awaitBeacon(page, Date.now() + 300000);
await dismissIntroduction(page);
await s.settle(3000);
for (const role of ["viewer", "editor", "viewer", "editor"]) {
  await roleButton(role).click();
  await s.settle(6000);
  console.log(role, "pressed", await roleButton(role).getAttribute("aria-pressed"), "windows", await page.evaluate(() => [...document.querySelectorAll("[data-window-id]")].map(e => e.getAttribute("data-window-id"))));
}
console.log("FAULTS", JSON.stringify(s.faults, null, 1));
await browser.close();
