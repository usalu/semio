const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const path = require("node:path");

(async () => {
  const { createServer } = await import("vite");
  const adapter = path.resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🗿️framework-exports/gltf-preview.ts");
  const plugin = { name: "actual-adapter", resolveId: id => id === "virtual:adapter" ? adapter : null };
  const server = await createServer({
    configFile: false, plugins: [plugin], root: __dirname, optimizeDeps: { noDiscovery: true }, logLevel: "error",
    server: { host: "127.0.0.1", port: 0, fs: { allow: [process.cwd()] } },
  });
  await server.listen();
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage();
    await page.goto(server.resolvedUrls.local[0] + "draco-vite.html");
    await page.waitForFunction(() => window.proof !== undefined);
    const result = await page.evaluate(() => window.proof);
    assert.deepEqual(result.positions, [0,0,0,1,0,0,0,1,0]);
    assert.deepEqual(result.second, result.positions);
    assert.equal(result.rejected, true);
    assert.ok(result.resources.every(resource => resource.status === 200));
    await page.waitForFunction(() => window.workerCounts().created === 3 && window.workerCounts().terminated === 3);
    const baseline = await page.evaluate(() => window.workerCounts());
    let releaseDecoder, recordDecoder;
    const decoderStarted = new Promise(resolve => { recordDecoder = resolve; });
    const resumeDecoder = new Promise(resolve => { releaseDecoder = resolve; });
    let pendingRequests = 0;
    await page.route(/draco_decoder\.wasm(?:\?|$)/u, async route => {
      pendingRequests++;
      recordDecoder();
      await resumeDecoder;
      await route.continue();
    });
    await page.route("**/sibling-fail.bin", async route => {
      await decoderStarted;
      await route.fulfill({ status: 404 });
    });
    try {
      await page.evaluate(() => { void window.runEarlyFailure(); });
      await page.waitForFunction(() => window.earlyRejected === true, null, { timeout: 10000 });
      assert.ok(pendingRequests > 0);
    } finally { releaseDecoder(); }
    await page.waitForFunction(prior => {
      const counts = window.workerCounts();
      return counts.created > prior && counts.created === counts.terminated;
    }, baseline.created, { timeout: 10000 });
    result.early = { pendingRequests, rejected: true, ...(await page.evaluate(() => window.workerCounts())) };
    console.log(JSON.stringify(result));
  } finally { await browser.close(); await server.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
