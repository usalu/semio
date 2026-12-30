/** 🧪️ Browser check of route authoring and the staged 3D preview. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

(async () => {
  const [origin, engine = "chromium"] = process.argv.slice(2);
  assert(origin, "Pass the staged site origin");
  const browser = engine === "webkit" ? await webkit.launch() : await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const width of [390, 1200]) {
      const context = await browser.newContext({ viewport: { width, height: 900 }, locale: "en-US" });
      try {
        const page = await context.newPage();
        const errors = [];
        page.on("pageerror", (error) => errors.push(error.message));
        await page.goto(new URL("#/playground/plan", origin).href);
        await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
        await page.getByRole("button", { name: /^City Car\b/i }).first().click();
        await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
        await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
        await page.getByRole("link", { name: "3D", exact: true }).click();
        const root = page.locator("[data-model-playground]");
        await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 90000 });
        const canvas = root.locator("[data-model-canvas]");
        const overlay = root.locator("[data-model-route]"), line = overlay.locator("path").first();
        await page.waitForFunction(() => /^M/.test(document.querySelector("[data-model-route] path")?.getAttribute("d") ?? ""));
        const initial = await line.getAttribute("d");
        assert((initial.match(/[ML]/g) || []).length > 100);
        assert.equal(await overlay.evaluate((node) => getComputedStyle(node).pointerEvents), "none");
        await root.getByRole("button", { name: "Plan (top view)", exact: true }).click();
        await page.waitForFunction((previous) => document.querySelector("[data-model-route] path")?.getAttribute("d") !== previous, initial);
        const plan = await line.getAttribute("d");
        await page.setViewportSize({ width: width - 80, height: 900 });
        await page.waitForFunction((previous) => document.querySelector("[data-model-route] path")?.getAttribute("d") !== previous, plan);
        await canvas.scrollIntoViewIfNeeded();
        assert(await overlay.evaluate((node) => {
          const box = node.getBoundingClientRect();
          const pairs = [...node.querySelector("path").getAttribute("d").matchAll(/[ML](-?[\d.]+),(-?[\d.]+)/g)];
          return pairs.some((pair) => {
            const x = box.left + Number(pair[1]), y = box.top + Number(pair[2]);
            return x >= 0 && x < innerWidth && y >= 0 && y < innerHeight && document.elementFromPoint(x, y)?.matches("canvas[data-model-canvas]");
          });
        }));
        await page.reload();
        await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 90000 });
        assert.equal(await line.getAttribute("d"), "");
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, width, pathPoints: (initial.match(/[ML]/g) || []).length, cameraAndResize: true, deselectedAfterReload: true }));
      } finally { await context.close(); }
    }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
