/** 🎞️ Downloads trimmed individual asset animations and checks the encoded duration. */
const assert = require("node:assert/strict");
const { buffer } = require("node:stream/consumers");
const { chromium, webkit } = require("playwright");

async function download(page, button) {
  const pending = page.waitForEvent("download", { timeout: 90000 });
  await button.click();
  const file = await pending;
  assert.equal(await file.failure(), null);
  return buffer(await file.createReadStream());
}

async function setNumber(container, name, value) {
  const field = container.getByLabel(name, { exact: true });
  await field.fill(String(value));
  await field.press("Tab");
}

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", acceptDownloads: true });
    const errors = [];
    const workers = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("worker", worker => workers.push(worker.url()));
    await page.goto(new URL("#/humans/walking-commuter", origin).href);
    await page.locator('[aria-controls="asset-export"]').click();
    const result = {};
    for (const format of ["glb", "fbx"]) {
      const options = page.locator(`#asset-export [data-format="${format}"]`);
      if (format === "glb") await options.getByLabel("GLB content", { exact: true }).selectOption({ label: "Animated clip" });
      await options.getByLabel("Clip", { exact: true }).selectOption("walk-cycle");
      await setNumber(options, "Clip start", 0.2);
      await setNumber(options, "Clip end", 0.8);
      await setNumber(options, "Clip sample rate", 8);
      const before = workers.length;
      const output = await download(page, options.getByRole("button", { name: /^Export /i }));
      assert(workers.length > before, `${format.toUpperCase()} encoding must run in a worker`);
      if (format === "glb") {
        assert.equal(output.subarray(0, 4).toString(), "glTF");
        const document = JSON.parse(output.subarray(20, 20 + output.readUInt32LE(12)).toString().trim());
        const inputs = document.animations.flatMap(animation => animation.samplers.map(sampler => document.accessors[sampler.input]));
        result.glbSeconds = Math.max(...inputs.map(input => input.max[0]));
      } else {
        const { FBXLoader } = await import("three/addons/loaders/FBXLoader.js");
        const bytes = output.buffer.slice(output.byteOffset, output.byteOffset + output.byteLength);
        result.fbxSeconds = new FBXLoader().parse(bytes, "").animations[0].duration;
      }
    }
    assert(Math.abs(result.glbSeconds - 0.6) < 0.0001);
    assert(Math.abs(result.fbxSeconds - 0.6) < 0.0001);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, ...result, workers }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
