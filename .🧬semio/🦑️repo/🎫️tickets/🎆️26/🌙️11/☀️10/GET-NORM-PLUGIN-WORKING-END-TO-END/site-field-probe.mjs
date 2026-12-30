// 🗺️ Which field rows a norm's windows offer after clicking the rows named: node site-field-probe.mjs <url> <norm> <row text> [more rows …]
const { chromium } = await import("playwright");
const [url, norm, ...steps] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 4000 }, locale: "en-US" });
await page.goto(`${url}/#${norm}`);
await page.locator("[role=treeitem]").first().waitFor({ timeout: 60000 });
await page.waitForTimeout(5000);
const dump = () => page.evaluate(() => [...document.querySelectorAll("[data-surface-window-id]:not([data-surface-window-id$=-checks])")].map(w => `${w.dataset.surfaceWindowId.split(":").pop()}: ${[...w.querySelectorAll("[role=treeitem], [data-slot=tree-section-row]")].map(e => (e.querySelector(":scope > * input, :scope > * [role=combobox]") ? "* " + e.id.split(/norm-inputs[.-]|field\./).pop() : e.textContent.replace(/\s+/g, " ").slice(0, 45))).join(" | ").slice(0, 2500)}`));
console.log("== opened", (await dump()).join("\n"));
for (const step of steps) {
  const row = page.locator("[data-surface-window-id]:not([data-surface-window-id$=-checks]) :is([role=treeitem], [data-slot=tree-section-row])").filter({ hasText: step }).first();
  await row.locator("[data-slot=tree-label]").first().click({ timeout: 8000 }).catch(async () => row.click({ timeout: 8000 }).catch(error => console.log(step, error.message.split("\n")[0])));
  await page.waitForTimeout(4000);
  console.log("== after", step, (await dump()).join("\n"));
}
await browser.close();
