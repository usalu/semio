/** 📦️ A direct model remains exportable while its catalog manifest is blocked. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require("playwright");
const isManifest = (url, origin, path) => path ? new URL(url).pathname === new URL(path, origin).pathname : decodeURIComponent(url).includes("staffage-document:") && decodeURIComponent(url).includes("/🗂️catalog/🔣️.json.mjs");
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18825", manifest = process.argv[3];
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
    const requests = [], errors = [];
    page.on("request", (request) => requests.push(request.url()));
    page.on("pageerror", (error) => errors.push(error.message));
    await page.route("**/*", (route) => isManifest(route.request().url(), origin, manifest) ? route.abort() : route.continue());
    await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
    await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    await page.getByRole("button", { name: "Export", exact: true }).click();
    const quick = page.getByRole("button", { name: "Quick export GLB", exact: true });
    await quick.waitFor({ timeout: 60000 });
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), quick.click()]);
    const bytes = fs.readFileSync(await download.path());
    const data = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    const gltf = await new GLTFLoader().parseAsync(data, "");
    assert(gltf.scene.children.length > 0);
    assert.equal(requests.filter((url) => isManifest(url, origin, manifest)).length, 0);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ file: download.suggestedFilename(), scenes: gltf.parser.json.scenes.length, bytes: bytes.length, manifestRequests: 0 }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
