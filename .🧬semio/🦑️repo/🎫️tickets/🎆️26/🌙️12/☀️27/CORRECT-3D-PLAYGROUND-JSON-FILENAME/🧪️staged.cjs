/** 🏷️ Checks real staged 3D playground JSON downloads after a Forces selection. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  assert(origin, "Pass the staged site origin");
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome", headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
    await page.getByRole("link", { name: "3D", exact: true }).click();
    await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 90000 });
    const model = page.locator("[data-model-playground]");
    await model.getByLabel("Representation", { exact: true }).selectOption("forces");
    await model.getByLabel("Format", { exact: true }).selectOption("json");
    for (const [label, value] of [["Start", "0.1"], ["End", "0.5"]]) { const field = model.getByLabel(label, { exact: true }); await field.fill(value); await field.press("Tab"); }
    let [file] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), model.getByRole("button", { name: "Export", exact: true }).click()]);
    assert.equal(file.suggestedFilename(), "staffage-playground_1-100-t0p10-0p50.json");
    const detailed = JSON.parse(fs.readFileSync(await file.path(), "utf8"));
    assert.equal(detailed.version, "semio.model/v1");
    assert.deepEqual(detailed.scenes.map((scene) => scene.id).sort(), ["s100-body", "s100-structure", "s100-thermal"]);
    assert(Math.abs(detailed.animations[0].durationS - 0.4) < 1e-6);
    await model.getByRole("button", { name: "Quick export formats" }).click();
    [file] = await Promise.all([page.waitForEvent("download", { timeout: 90000 }), page.getByRole("menuitem", { name: "JSON", exact: true }).click()]);
    assert.equal(file.suggestedFilename(), "staffage-playground_1-100.json");
    const quick = JSON.parse(fs.readFileSync(await file.path(), "utf8"));
    assert.deepEqual(quick.scenes.map((scene) => scene.id).sort(), ["s100-body", "s100-structure", "s100-thermal"]);
    assert(quick.animations[0].durationS > 0.4);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, detailed: "staffage-playground_1-100-t0p10-0p50.json", quick: file.suggestedFilename(), modes: quick.scenes.length }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
