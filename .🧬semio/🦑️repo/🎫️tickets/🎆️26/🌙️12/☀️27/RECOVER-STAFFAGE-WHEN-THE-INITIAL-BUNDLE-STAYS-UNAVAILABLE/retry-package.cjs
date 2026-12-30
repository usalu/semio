/** 🧪️ Fault-injects the real hashed entry and uses the packaged Pages 404 document. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18794";
const address = origin + "/?theme=dark#/playground/plan";
const recoveryPrefix = "/__staffage_recovery-";

async function check(browser, engine, denied) {
  const page = await browser.newPage({ locale: denied ? "en-US" : "de-CH", viewport: { width: 320, height: 760 } });
  page.setDefaultTimeout(30000);
  try {
    const recovery = await (await page.request.get(origin + "/404.html")).text();
    const entryScript = recovery.match(/<script\b[^>]*\bid="staffage-entry"[^>]*\bsrc="([^"]+)"/u)?.[1];
    assert(entryScript);
    const entry = new URL(entryScript, origin).pathname;
    let blocked = true;
    const documents = [];
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    if (denied) await page.addInitScript(() => {
      const read = Storage.prototype.getItem;
      Storage.prototype.getItem = function (key) {
        if (this === window.sessionStorage) throw new Error("session storage disabled");
        return read.call(this, key);
      };
    });
    await page.route("**/*", (route) => {
      const { pathname } = new URL(route.request().url());
      if (route.request().isNavigationRequest()) documents.push(pathname);
      if (pathname.startsWith(recoveryPrefix)) return route.fulfill({ status: 404, contentType: "text/html", body: recovery });
      if (pathname === entry && blocked) return route.abort("failed");
      return route.continue();
    });
    await page.goto(address, { waitUntil: "commit" });
    const retry = page.getByRole("button", { name: denied ? "Try again" : "Erneut versuchen", exact: true });
    await retry.waitFor();
    assert(await retry.evaluate((button) => button === document.activeElement));
    assert.equal(documents.length, denied ? 1 : 2);
    blocked = false;
    await page.keyboard.press("Enter");
    await page.locator('[data-page="playground"] [data-stage="plan"]').waitFor();
    await page.waitForURL(address);
    assert.equal(documents.length, denied ? 2 : 3);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, deniedStorage: denied, documents: documents.length, stage: "plan", addressRestored: true }));
  } finally {
    await page.close();
  }
}

(async () => {
  for (const [engine, api, options] of [["chromium", chromium, { channel: "chrome" }], ["webkit", webkit, {}]]) {
    const browser = await api.launch({ headless: true, ...options });
    try {
      await check(browser, engine, false);
      await check(browser, engine, true);
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
