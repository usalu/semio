/** 🚑️ Fails the first bundled asset chunk and records recovery/fallback. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");
(async () => {
  const [origin, manifestPath, assetPath, selected] = process.argv.slice(2);
  assert(origin, "Pass the site origin");
  const matches = (url, path, text) => path ? new URL(url).pathname === new URL(path, origin).pathname : decodeURIComponent(url).includes(text);
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]].filter(([name]) => !selected || selected === name)) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US" });
      let assetRequests = 0, manifestRequests = 0;
      const events = [], started = Date.now();
      let recovered;
      const recoveryNavigation = new Promise((resolve) => { recovered = resolve; });
      const event = (kind, url, detail) => { if (url.includes("__staffage_recovery-") || (assetPath && matches(url, assetPath, "")) || (manifestPath && matches(url, manifestPath, ""))) events.push({ ms: Date.now() - started, kind, path: decodeURIComponent(new URL(url).pathname), detail }); };
      page.on("request", (request) => event("request", request.url(), request.resourceType()));
      page.on("requestfailed", (request) => event("failed", request.url(), request.failure()?.errorText));
      page.on("response", (response) => event("response", response.url(), response.status()));
      page.on("framenavigated", (frame) => { if (frame === page.mainFrame()) { event("navigation", frame.url(), "main"); if (frame.url().includes("__staffage_recovery-")) recovered(); } });
      const recovery = assetPath ? await (await page.request.get(`${origin}/404.html`)).body() : null;
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page.route("**/*", async (route) => {
        const url = route.request().url();
        if (recovery !== null && new URL(url).pathname.startsWith("/__staffage_recovery-")) { if (process.env.RECOVERY_DELAY_MS) await new Promise((resolve) => setTimeout(resolve, Number(process.env.RECOVERY_DELAY_MS))); return route.fulfill({ status: 404, contentType: "text/html", body: recovery }); }
        if (manifestPath ? matches(url, manifestPath, "") : matches(url, undefined, "staffage-document:") && decodeURIComponent(url).includes("/🗂️catalog/🔣️.json.mjs")) manifestRequests++;
        if (matches(url, assetPath, "staffage-asset:") && (assetPath || decodeURIComponent(url).includes("walking-commuter"))) {
          assetRequests++;
          if (assetRequests === 1) return route.abort("failed");
        }
        return route.continue();
      });
      await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
      let timeout;
      try { await Promise.race([recoveryNavigation, new Promise((_, reject) => { timeout = setTimeout(() => reject(new Error("Recovery navigation timed out")), 30000); })]); } finally { clearTimeout(timeout); }
      await page.waitForFunction(() => document.querySelector('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]'), null, { timeout: 90000 });
      assert(await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]').count() > 0, "The model must recover after the failed request");
      assert(assetRequests >= 2);
      assert(manifestRequests <= 1);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, assetRequests, manifestRequests, title: await page.title(), events }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
