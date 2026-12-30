// 🔤️ Raw identifiers each viewer window of one norm shows, with their surroundings: node site-viewer-names-probe.mjs <url> <norm>
const { chromium } = await import("playwright");
const [url, norm] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 2400 }, locale: "en-US" });
await page.goto(`${url}/#${norm}`);
await page.locator("[role=treeitem]").first().waitFor({ timeout: 60000 });
await page.waitForTimeout(4000);
await page.getByText(/^(Viewer|Betrachter)/).first().click({ timeout: 8000 });
await page.waitForTimeout(12000);
console.log(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-surface-window-id]")].map(w => [w.dataset.surfaceWindowId, [...w.innerText.matchAll(/\b[a-z]{2,}[A-Z][A-Za-z0-9]*\b|\b[a-z]{2,}_[a-z_]+\b/g)].slice(0, 8).map(m => w.innerText.slice(Math.max(0, m.index - 90), m.index + 50).replace(/\s+/g, " "))])), null, 1));
await browser.close();
