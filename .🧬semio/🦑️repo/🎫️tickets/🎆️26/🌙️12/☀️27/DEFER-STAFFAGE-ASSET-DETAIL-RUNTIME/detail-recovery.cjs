/** 🛟️ Rejects an initial route chunk and verifies Pages-style recovery of the destination. */
const assert = require("node:assert/strict");
const { createServer } = require("node:http");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, chunk, engine = "chromium", route = "#/humans/walking-commuter", ready = '[aria-controls="asset-export"]', width = "390"] = process.argv.slice(2);
  assert(origin && chunk);
  const manual = process.env.STAFFAGE_MANUAL_RECOVERY === "true";
  const failedUrls = new Set();
  let allowed = !manual;
  let attempts = 0;
  let recoveries = 0;
  const server = createServer(async (request, response) => {
    try {
      const upstream = new URL(request.url, origin);
      const recovery = upstream.pathname.startsWith("/__staffage_recovery-");
      if (decodeURI(upstream.pathname).endsWith("/" + chunk)) {
        attempts++;
        if (!allowed || failedUrls.size === 0) failedUrls.add(upstream.href);
        if (failedUrls.has(upstream.href)) {
          response.writeHead(Number(process.env.STAFFAGE_CHUNK_FAILURE ?? 404), { "Cache-Control": "no-store" }).end();
          return;
        }
      }
      if (recovery) {
        recoveries++;
        upstream.pathname = "/404.html";
      }
      const file = await fetch(upstream);
      response.writeHead(recovery ? 404 : file.status, { "Content-Type": file.headers.get("content-type") ?? "application/octet-stream", "Cache-Control": "no-store" });
      response.end(Buffer.from(await file.arrayBuffer()));
    } catch (error) {
      response.writeHead(502).end(String(error));
    }
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: Number(width), height: 844 }, locale: "en-US" });
    const destination = new URL(route, `http://127.0.0.1:${server.address().port}/`);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(destination.href, { waitUntil: "domcontentloaded" });
    if (manual) {
      const retry = page.getByRole("button", { name: "Try again", exact: true });
      await retry.waitFor();
      allowed = true;
      await retry.click();
    }
    await page.locator(ready).first().waitFor().catch(async error => {
      console.error(JSON.stringify({ engine, attempts, recoveries, url: page.url(), errors, text: (await page.locator("body").innerText()).slice(0, 500) }));
      throw error;
    });
    assert.equal(page.url(), destination.href);
    assert.equal(recoveries, 1);
    assert(attempts > failedUrls.size);
    console.log(JSON.stringify({ engine, route, attempts, failedUrls: failedUrls.size, recoveries, manual, returnedToRoute: true }));
  } finally {
    await browser.close();
    server.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
