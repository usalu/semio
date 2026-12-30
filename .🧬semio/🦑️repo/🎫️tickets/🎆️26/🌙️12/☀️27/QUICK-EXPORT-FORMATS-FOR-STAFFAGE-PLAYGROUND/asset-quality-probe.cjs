/** 🔺️ Checks that the detailed quality control reaches both model encoders. */
const assert = require("node:assert/strict");
const { buffer } = require("node:stream/consumers");
const { chromium, webkit } = require("playwright");

function triangles(scene) {
  let count = 0;
  scene.traverse(object => { if (object.isMesh) count += (object.geometry.index?.count ?? object.geometry.attributes.position.count) / 3; });
  return count;
}

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  const { GLTFLoader } = await import("three/addons/loaders/GLTFLoader.js");
  const { FBXLoader } = await import("three/addons/loaders/FBXLoader.js");
  const load = {
    glb: async bytes => (await new GLTFLoader().parseAsync(bytes, "")).scenes.map(triangles),
    fbx: async bytes => [triangles(new FBXLoader().parse(bytes, ""))],
  };
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, locale: "en-US", acceptDownloads: true, hasTouch: true });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(new URL("#/humans/walking-commuter", origin).href);
    await page.locator('[aria-controls="asset-export"]').tap();
    const results = [];
    for (const format of ["glb", "fbx"]) {
      const card = page.locator(`#asset-export [data-format="${format}"]`);
      const quality = card.getByLabel("Curved geometry quality", { exact: true });
      assert.equal(await quality.inputValue(), "authored");
      const read = async () => {
        const download = page.waitForEvent("download", { timeout: 90000 });
        await card.getByRole("button", { name: /^Export /i }).tap();
        const file = await download;
        assert.equal(await file.failure(), null);
        const bytes = await buffer(await file.createReadStream());
        const scenes = await load[format](bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
        return { filename: file.suggestedFilename(), scenes };
      };
      const authored = await read();
      await quality.selectOption("fine");
      const fine = await read();
      assert.match(fine.filename, new RegExp(`-fine\\.${format}$`));
      assert.equal(fine.scenes.length, authored.scenes.length);
      assert(fine.scenes.some((count, index) => count > authored.scenes[index]));
      assert(fine.scenes.every((count, index) => count >= authored.scenes[index]));
      results.push({ format, authored, fine });
    }
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, results }));
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
