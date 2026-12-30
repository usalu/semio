/** 🎨️ View > Set Theme by hand: what the choice offers and what changes. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void) => {
  const look = () => page.evaluate(`JSON.stringify({ html: document.documentElement.className, data: { ...document.documentElement.dataset }, body: getComputedStyle(document.body).backgroundColor, root: getComputedStyle(document.querySelector("[data-semio-os-ready]") ?? document.body).backgroundColor, navbar: getComputedStyle(document.querySelector("[role=menubar]").parentElement).backgroundColor })`);
  say("before", await look());
  say("menu", await page.evaluate('window.__h.menu("View", "Set Theme")'));
  const theme = page.getByRole("combobox", { name: "Theme", exact: true }).filter({ visible: true }).first();
  await theme.press("ArrowDown");
  const options = page.getByRole("option");
  say("options", JSON.stringify(await options.allTextContents()));
  await options.filter({ hasText: /dark/iu }).first().click();
  const run = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  say("execute aria-disabled", await run.getAttribute("aria-disabled"));
  await run.click();
  await page.waitForTimeout(4000);
  say("after", await look());
};
