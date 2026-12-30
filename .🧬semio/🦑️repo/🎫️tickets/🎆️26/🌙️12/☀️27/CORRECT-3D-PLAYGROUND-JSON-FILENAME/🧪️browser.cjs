/** 🏷️ Checks actual detailed and quick JSON downloads in native browsers. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium, webkit } = require("playwright");

(async () => {
  for (const [name, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto("http://127.0.0.1:18793/");
      await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 60000 });
      await page.getByLabel("Representation", { exact: true }).selectOption("forces");
      await page.getByLabel("Format", { exact: true }).selectOption("json");
      for (const [label, value] of [["Start", "0.5"], ["End", "2.5"]]) { const field = page.getByLabel(label, { exact: true }); await field.fill(value); await field.press("Tab"); }
      let waiting = page.waitForEvent("download", { timeout: 60000 });
      await page.getByRole("button", { name: "Export", exact: true }).click();
      let file = await waiting;
      assert.equal(file.suggestedFilename(), "staffage-playground_1-100-t0p50-2p50.json");
      const detailed = JSON.parse(fs.readFileSync(await file.path(), "utf8"));
      assert.equal(detailed.version, "semio.model/v1");
      assert.deepEqual(detailed.scenes.map((scene) => scene.id).sort(), ["s100-body", "s100-structure", "s100-thermal"]);
      assert(Math.abs(detailed.animations[0].durationS - 2) < 1e-6);
      await page.getByRole("button", { name: "Quick export formats" }).click();
      const json = page.getByRole("menuitem", { name: "JSON", exact: true });
      await json.focus();
      [file] = await Promise.all([page.waitForEvent("download", { timeout: 60000 }), json.press("Enter")]);
      assert.equal(file.suggestedFilename(), "staffage-playground_1-100.json");
      const quick = JSON.parse(fs.readFileSync(await file.path(), "utf8"));
      assert.deepEqual(quick.scenes.map((scene) => scene.id).sort(), ["s100-body", "s100-structure", "s100-thermal"]);
      assert(Math.abs(quick.animations[0].durationS - 3) < 1e-6);
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ engine: name, detailed: "staffage-playground_1-100-t0p50-2p50.json", quick: file.suggestedFilename(), modes: quick.scenes.length }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
