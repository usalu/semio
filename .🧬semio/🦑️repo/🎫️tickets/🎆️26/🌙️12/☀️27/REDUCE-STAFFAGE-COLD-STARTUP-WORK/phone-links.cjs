/** 📱️ Verifies the final phone list exposes asset names and measurements to the accessibility tree. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true, locale: "en-US" });
    await page.goto(new URL("#/humans", origin).href);
    const asset = page.getByRole("link", { name: "Walking Commuter", exact: true });
    await asset.waitFor();
    const description = await asset.evaluate((link) => document.getElementById(link.getAttribute("aria-describedby"))?.textContent);
    assert.match(description, /\d.*m/);
    await asset.tap();
    await page.getByRole("heading", { name: "Walking Commuter", exact: true }).waitFor();
    assert.equal(new URL(page.url()).hash, "#/humans/walking-commuter");
    console.log(JSON.stringify({ engine, title: "Walking Commuter", description }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
