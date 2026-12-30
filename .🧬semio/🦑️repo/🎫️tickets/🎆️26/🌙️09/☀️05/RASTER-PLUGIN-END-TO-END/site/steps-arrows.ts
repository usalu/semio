/** ⌨️ Keyboard painting: does each arrow move the paint position, and is each mark where it says. */
import type { Page } from "playwright";

export default async (page: Page, say: (...text: unknown[]) => void) => {
  await page.getByRole("button", { name: "Add pixel layer", exact: true }).first().click();
  await page.waitForTimeout(3000);
  const editor = page.locator('[data-surface-id$=":raster-composite"]').getByRole("application").first();
  const status = () => page.evaluate(`[...document.querySelectorAll("[role=status]")].map(n => n.textContent.trim()).filter(t => /column|Edit/u.test(t)).join(" ; ")`);
  await editor.focus();
  await page.keyboard.press("b");
  await page.waitForTimeout(3000);
  await editor.focus();
  for (const [key, times] of [["Enter", 0], ["Enter", 40], ["Space", 40]] as const) {
    for (let i = 0; i < times; i++) await page.keyboard.press("ArrowRight");
    say("moved", times, "status", await status(), "focus", await page.evaluate("document.activeElement?.getAttribute('role') + ' ' + document.activeElement?.getAttribute('aria-label')"));
    await page.keyboard.press(key);
    await page.waitForTimeout(5000);
    say(key, "status", await status());
  }
  say("export", await page.evaluate(`window.__h.exportAs("PNG").then(f => f ? f[1].size : "none")`));
  await editor.focus();
  for (let i = 0; i < 40; i++) await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(2000);
  say("after export, moved 40 down: focus", await page.evaluate("document.activeElement?.getAttribute('aria-label')"), "status", await status());
  await page.keyboard.press("Enter");
  await page.waitForTimeout(6000);
  say("Enter after export", "status", await status());
};
