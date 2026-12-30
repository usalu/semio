/** 🇩🇪️ The German page: its menu bar and where the source offer is. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void) => {
  say("lang", await page.locator("html").getAttribute("lang"));
  const bar = page.getByRole("menubar").first();
  say("menubar", JSON.stringify(await bar.locator("button").allTextContents()));
  say("named Hilfe", await page.getByRole("menubar").getByRole("button", { name: "Hilfe", exact: true }).count(), "menuitem Hilfe", await page.getByRole("menubar").getByRole("menuitem", { name: "Hilfe", exact: true }).count());
  await bar.getByText("Hilfe", { exact: true }).first().click();
  await page.waitForTimeout(1500);
  say("help entries", JSON.stringify((await page.locator("[role=menu] [role^=menuitem]").allTextContents()).map((text) => text.trim())));
};
