/** 🛟️ Rejects the real hashed asset and delays catalog fallback while recording document navigation. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
const { setTimeout: delay } = require("node:timers/promises");

const [origin, manifestPath, assetPath] = process.argv.slice(2);
assert(origin && manifestPath && assetPath);
const manifest = new URL(manifestPath, origin).pathname;
const asset = new URL(assetPath, origin).pathname;
const address = origin + "/?check=catalog#/humans/walking-commuter?vp=model";
const recovery = "/__staffage_recovery-";

async function check(browser, engine, fallbackFails) {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 390, height: 844 } });
  page.setDefaultTimeout(45000);
  try {
    const fallbackPage = await (await page.request.get(origin + "/404.html")).body();
    const documents = [];
    let blocked = 0;
    let assetRequests = 0;
    let manifestRequests = 0;
    let manifestReleased = false;
    let recoveryServed = false;
    await page.route("**/*", async (route) => {
      const { pathname } = new URL(route.request().url());
      if (route.request().isNavigationRequest()) documents.push(pathname);
      if (pathname.startsWith(recovery)) {
        recoveryServed = true;
        await delay(450);
        return route.fulfill({ status: 404, contentType: "text/html", body: fallbackPage });
      }
      if (pathname === manifest) {
        manifestRequests++;
        await delay(240);
        manifestReleased = true;
      }
      if (pathname === asset) {
        assetRequests++;
        if (assetRequests === 1 || (fallbackFails && !recoveryServed)) {
          blocked++;
          return route.abort("failed");
        }
      }
      return route.continue();
    });
    await page.goto(address, { waitUntil: "commit" });
    await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]').first().waitFor();
    await page.waitForURL(address);
    await delay(550);
    const report = { engine, fallbackFails, documents, assetRequests, manifestRequests, blocked, manifestReleased };
    console.log(JSON.stringify(report));
    assert(manifestReleased, "the delayed manifest must be used");
    assert.equal(documents.filter((path) => path.startsWith(recovery)).length, fallbackFails ? 1 : 0);
    assert.equal(blocked, fallbackFails ? 2 : 1);
    assert.equal(assetRequests, fallbackFails ? 3 : 2);
    assert.equal(manifestRequests, 1);
  } finally { await page.close(); }
}

(async () => {
  const selection = process.env.STAFFAGE_CATALOG_RECOVERY_ENGINE ?? "chromium";
  for (const [name, engine, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    if (selection !== "all" && selection !== name) continue;
    const browser = await engine.launch({ headless: true, ...options });
    try {
      await check(browser, name, false);
      if (!process.env.STAFFAGE_CATALOG_RECOVERY_SUCCESS_ONLY) await check(browser, name, true);
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
