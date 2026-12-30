/** 📦️ A direct model hydrates its remaining volumes before complete GLB export. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require("playwright");
const partScale = (url) => { const path = decodeURIComponent(new URL(url).pathname); const match = path.match(/staffage-volume-(50|100|200|500)-/u) ?? path.match(/@staffage-volume\/[0-9a-f]+\/(50|100|200|500)$/u); return match ? Number(match[1]) : null; };
(async () => {
  const origin = process.argv[2] ?? "http://127.0.0.1:18828";
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
    const volumes = [], errors = [];
    page.on("request", (request) => { if (partScale(request.url()) !== null) volumes.push(request.url()); });
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
    await page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first().waitFor({ timeout: 90000 });
    assert.deepEqual(volumes.map((url) => partScale(url)), [100]);
    await page.getByRole("button", { name: "Export", exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), page.getByRole("button", { name: "Quick export GLB", exact: true }).click()]);
    const bytes = fs.readFileSync(await download.path());
    const gltf = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
    assert(gltf.parser.json.scenes.length >= 12);
    assert.deepEqual(volumes.map((url) => partScale(url)).sort((a, b) => a - b), [50, 100, 200, 500]);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ file: download.suggestedFilename(), scenes: gltf.parser.json.scenes.length, volumes }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
