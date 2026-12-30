/** 🔬️ Prints what a property row of the object window offers the keyboard. */
import { join } from "node:path";
import { chromium } from "playwright";
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await page.goto(process.env.PDF_PANE_URL!);
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady !== undefined, null, { timeout: 240_000 });
  await page.waitForTimeout(3000);
  const row = page.locator('[id$="/pdf-page-title.row"]').first();
  console.log("PASS row", await row.evaluate(element => JSON.stringify({ role: element.getAttribute("role"), tabindex: element.getAttribute("tabindex"), slot: element.getAttribute("data-slot"), inside: element.closest('[role="treeitem"]')?.id, controls: [...element.querySelectorAll("input, textarea, select, button, [tabindex]")].map(control => `${control.tagName} ${control.getAttribute("type") ?? ""} ${control.getAttribute("tabindex") ?? ""} ${control.getAttribute("aria-label") ?? ""} ${control.getAttribute("data-slot") ?? ""}`).slice(0, 6) })));
  await row.focus();
  await page.keyboard.press("F2");
  await page.waitForTimeout(1000);
  console.log("PASS after F2", await page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.id}`));
  for (const at of [1, 2, 3]) { await page.keyboard.press("Tab"); console.log("PASS tab", at, await page.evaluate(() => `${document.activeElement?.tagName} ${document.activeElement?.getAttribute("aria-label")} ${document.activeElement?.id.slice(-50)}`)); }
} finally { await browser.close(); }
