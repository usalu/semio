/** 🎭️ Verifies selected style requests and cancellation in real Staffage browsers. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { chromium, webkit } = require("playwright");

const [origin, attribution] = process.argv.slice(2);
assert(origin);
const styles = ["aquarell", "futuristic", "goofy", "manga", "retro"];
const definitions = attribution ? JSON.parse(readFileSync(attribution, "utf8")) : undefined;
const renditionPaths = new Map(definitions ? styles.map((style) => {
  const marker = `/walking-commuter/🎭️styles/${style}/🔣️.json.mjs`;
  const matches = definitions.filter(({ facade, modules }) => [facade, ...modules.map((module) => module.id)].some((id) => id?.replaceAll("\\", "/").endsWith(marker)));
  assert.equal(matches.length, 1, `Missing attribution for ${style}`);
  return [`/${matches[0].file}`, style];
}) : []);
function rendition(url) {
  const path = decodeURIComponent(new URL(url).pathname);
  return definitions ? renditionPaths.get(path) : styles.find((style) => path.includes(`/walking-commuter/🎭️styles/${style}/`));
}

(async () => {
  for (const [engine, type, options, width] of [["chromium", chromium, { channel: "chrome" }, 390], ["webkit", webkit, {}, 1440]]) {
    const browser = await type.launch({ ...options, headless: true });
    try {
      const page = await browser.newPage({ viewport: { width, height: 900 }, locale: "en-US", hasTouch: width < 400 });
      const requests = [];
      const errors = [];
      let release;
      const wait = new Promise((resolve) => { release = resolve; });
      page.on("pageerror", (error) => errors.push(error.message));
      page.on("request", (request) => { const name = rendition(request.url()); if (name) requests.push(name); });
      await page.route("**/*", async (route) => {
        if (rendition(route.request().url()) === "goofy") await wait;
        await route.continue();
      });
      try {
        await page.goto(`${origin}/#/humans/walking-commuter?vp=model`, { waitUntil: "domcontentloaded" });
        const stage = page.locator('[data-model-stage][data-asset="walking-commuter"][data-state="ready"]:visible').first();
        await stage.waitFor({ timeout: 90000 });
        assert.deepEqual(requests, []);
        const summary = page.locator("summary").filter({ hasText: "Viewer controls" });
        if (await summary.isVisible()) await summary.click();
        const form = page.getByRole("form", { name: "Viewer controls" });
        const goofy = form.getByRole("radio", { name: "Goofy", exact: true });
        await goofy.click();
        await page.getByText("Loading the Goofy rendition", { exact: true }).waitFor();
        await form.getByRole("button", { name: "Cancel", exact: true }).click();
        await form.getByRole("button", { name: "Try again", exact: true }).click();
        release();
        await page.waitForFunction(() => [...document.querySelectorAll('button[role="radio"]')].some((button) => button.textContent === "Goofy" && button.getAttribute("aria-checked") === "true"), undefined, { timeout: 30000 });
        assert.deepEqual(requests, ["goofy"]);
        await form.getByRole("radio", { name: "Realistic", exact: true }).click();
        await goofy.click();
        assert.equal(await goofy.getAttribute("aria-checked"), "true");
        await form.getByRole("radio", { name: "Retro", exact: true }).click();
        await page.waitForFunction(() => [...document.querySelectorAll('button[role="radio"]')].some((button) => button.textContent === "Retro" && button.getAttribute("aria-checked") === "true"), undefined, { timeout: 30000 });
        assert.deepEqual(requests, ["goofy", "retro"]);
        assert.deepEqual(errors, []);
        console.log(JSON.stringify({ engine, width, cold: 0, requests, cancelRetry: true, cacheReuse: true }));
      } finally { release(); }
      const comparison = await browser.newPage({ viewport: { width, height: 900 }, locale: "en-US" });
      const compared = [];
      comparison.on("request", (request) => { const name = rendition(request.url()); if (name) compared.push(name); });
      const completed = [];
      comparison.on("requestfinished", (request) => { const name = rendition(request.url()); if (name) completed.push(name); });
      const panels = `${origin}/#/compare?p=walking-commuter~dark-line~~~~goofy&p=walking-commuter~dark-line~~~~retro&scale=100`;
      await comparison.goto(panels, { waitUntil: "domcontentloaded" });
      await comparison.locator('[data-compare-pane="1"]').waitFor({ timeout: 90000 });
      for (let attempt = 0; completed.length < 2 && attempt < 150; attempt++) await new Promise((resolve) => setTimeout(resolve, 200));
      assert.deepEqual(compared.sort(), ["goofy", "retro"]);
      assert.deepEqual(completed.sort(), ["goofy", "retro"]);
      assert.deepEqual(await comparison.getByLabel("Style", { exact: true }).evaluateAll((fields) => fields.map((field) => field.value)), ["goofy", "retro"]);
      console.log(JSON.stringify({ engine, width, compareRequests: compared }));
    } finally { await browser.close(); }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
