/** 🎚️ Live-source detailed quality, quick export, and independent model decoding. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium, webkit } = require("playwright");
(async () => {
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const { FBXLoader } = await import("three/examples/jsm/loaders/FBXLoader.js");
  const decode = async (download, format) => {
    const bytes = fs.readFileSync(await download.path());
    const data = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    const root = format === "glb" ? (await new GLTFLoader().parseAsync(data, "")).scene : new FBXLoader().parse(data, "");
    let triangles = 0;
    root.traverse((node) => { if (node.isMesh) triangles += (node.geometry.index?.count ?? node.geometry.attributes.position.count) / 3; });
    return triangles;
  };
  for (const [engine, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto(process.argv[2] ?? "http://127.0.0.1:18795/");
      await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 90000 });
      const quality = page.getByLabel("Curved geometry quality", { exact: true });
      assert.equal(await quality.inputValue(), "authored");
      const result = {};
      for (const format of ["glb", "fbx"]) {
        await page.getByLabel("Format", { exact: true }).selectOption(format);
        await quality.selectOption("authored");
        let pending = page.waitForEvent("download", { timeout: 90000 });
        await page.getByRole("button", { name: "Export", exact: true }).click();
        const authored = await pending;
        await quality.selectOption("fine");
        pending = page.waitForEvent("download", { timeout: 90000 });
        await page.getByRole("button", { name: "Export", exact: true }).click();
        const fine = await pending;
        assert.match(fine.suggestedFilename(), /-fine/);
        result[format] = { authored: await decode(authored, format), fine: await decode(fine, format) };
        assert(result[format].fine > result[format].authored);
      }
      let pending = page.waitForEvent("download", { timeout: 90000 });
      await page.getByRole("button", { name: "Quick export GLB" }).click();
      const quick = await pending;
      assert.doesNotMatch(quick.suggestedFilename(), /-fine/);
      assert.equal(await decode(quick, "glb"), result.glb.authored);
      let unexpected = false;
      const onDownload = () => { unexpected = true; };
      page.on("download", onDownload);
      await page.getByRole("button", { name: "Export", exact: true }).click();
      await page.getByRole("button", { name: "Cancel", exact: true }).click();
      await page.getByText("Export cancelled", { exact: false }).waitFor({ timeout: 10000 });
      assert.equal(unexpected, false);
      page.off("download", onDownload);
      await page.getByLabel("Format", { exact: true }).selectOption("json");
      assert.equal(await quality.count(), 0);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine, ...result }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
