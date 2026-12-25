/** 🔎️ Opens the served Forms site in Fill mode and reports where the dock tab and the form title sit. */
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
const here = fileURLToPath(new URL(".", import.meta.url));
const root = here + "../../../../../../../";
const { chromium } = createRequire(createRequire(root + "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts").resolve("@playwright/test"))("playwright");
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
await page.goto(process.argv[2], { waitUntil: "domcontentloaded" });
await page.locator("[data-ui-node-key=forms-try], [data-surface-id]").first().waitFor({ timeout: 180000 });
const skip = page.getByRole("button", { name: /skip/i });
if (await skip.count()) await skip.first().click();
await page.getByRole("button", { name: /fill/i }).first().click();
await page.locator("[data-ui-node-key=forms-try]").first().waitFor({ timeout: 60000 });
await page.waitForTimeout(2000);
const report = await page.evaluate(() => {
  const el = document.querySelector('[data-slot="window-dead-line-scroll"]');
  const walk = [];
  let node = el;
  for (let depth = 0; node && depth < 5; depth++) { const kids = [...node.children].filter((child) => !child.matches(".sr-only, [hidden]")); walk.push([node.tagName, node.dataset.slot, node.dataset.windowContentLayout, kids.length, node.getAttribute("style")]); node = kids[0]; }
  return { walk, outer: el.outerHTML.slice(0, 500) };
});
console.log(JSON.stringify(report, null, 1));
await page.screenshot({ path: here + "🗑️generated/gaps/fill.png" });
await browser.close();
