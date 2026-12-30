/** 📐️ The indexed head fetches only the requested 1:100 part. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18827";
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage();
      const volumes = [], errors = [];
      page.on("request", (request) => { if (request.url().includes("@staffage-volume/")) volumes.push(new URL(request.url()).pathname); });
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto(origin);
      await page.getByText(/^ready:walking-commuter:/).waitFor({ timeout: 60000 });
      assert.equal(volumes.length, 1);
      assert(volumes[0].endsWith("/100"));
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, state: await page.locator("#state").innerText(), volumes }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
