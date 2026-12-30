/** 🧪️ Native browser evidence for the 3D route overlay prototype. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium, webkit } = require("playwright");

(async () => {
  for (const [name, type, options] of [["chromium", chromium, { channel: "chrome", headless: true }], ["webkit", webkit, { headless: true }]]) {
    const browser = await type.launch(options);
    try {
      for (const width of [390, 1200]) {
        const page = await browser.newPage({ viewport: { width, height: 900 }, locale: "en-US", acceptDownloads: true });
        const errors = [];
        page.on("pageerror", (error) => errors.push(error.message));
        await page.goto("http://127.0.0.1:18791/");
        const root = page.locator("[data-model-playground]");
        await root.waitFor({ timeout: 60000 });
        await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 60000 });
        const overlay = page.locator("[data-model-route]"), line = overlay.locator("path").first();
        await page.waitForFunction(() => /^M/.test(document.querySelector("[data-model-route] path")?.getAttribute("d") ?? ""));
        const first = await line.getAttribute("d");
        assert.equal(await overlay.getAttribute("aria-hidden"), "true");
        assert.equal(await overlay.evaluate((node) => getComputedStyle(node).pointerEvents), "none");
        assert(await overlay.evaluate((node) => {
          const rect = node.getBoundingClientRect();
          const match = node.querySelector("path").getAttribute("d").match(/[ML](-?[\d.]+),(-?[\d.]+)/);
          const x = rect.left + Number(match[1]), y = rect.top + Number(match[2]);
          return document.elementFromPoint(x, y)?.matches("canvas[data-model-canvas]") === true;
        }));
        await page.locator("#camera").click();
        await page.waitForFunction((previous) => document.querySelector("[data-model-route] path")?.getAttribute("d") !== previous, first);
        const plan = await line.getAttribute("d");
        await page.setViewportSize({ width: width - 80, height: 900 });
        await page.waitForFunction((previous) => document.querySelector("[data-model-route] path")?.getAttribute("d") !== previous, plan);
        await page.getByLabel("Format", { exact: true }).selectOption("json");
        async function model() {
          const download = page.waitForEvent("download", { timeout: 60000 });
          await page.getByRole("button", { name: "Export", exact: true }).click();
          return fs.readFileSync(await (await download).path());
        }
        const selected = await model();
        await page.locator("#select").click();
        await page.waitForFunction(() => document.querySelector("[data-model-route] path")?.getAttribute("d") === "");
        const deselected = await model();
        assert(selected.equals(deselected));
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine: name, width, pathPoints: (first.match(/[ML]/g) || []).length, exportsMatch: true }));
        await page.close();
      }
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
