const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const consolePath = path.join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console");
const read = file => fs.readFileSync(path.join(consolePath, file), "utf8");
const html = read("index.html").replace(/\/\* ([a-z]+\.(?:css|js)) \*\//g, (marker, file) =>
  fs.existsSync(path.join(consolePath, file)) ? read(file) : marker);
const now = Date.now() - 15_000;
const nodes = ["alpha", "beta"].map(id => ({
  id, at: now, os: "Linux", cpu: 65, memory: 48, power: 23, accounts: [],
  programs: [], processes: [], blockers: [], controllable: true, online: true,
}));
const samples = nodes.flatMap(({ id }, index) => [7200, index ? 65 : 35, 0].map((seconds, step) => ({
  node: id, at: now - seconds * 1000, cpu: 15 + index * 45 + step * 4, memory: 40 + step, power: 10 + step,
})));

(async () => {
  const channel = fs.existsSync(chromium.executablePath()) ? undefined : "chrome";
  const browser = await chromium.launch({ channel });
  try {
    const page = await browser.newPage({ locale: "en", viewport: { width: 1200, height: 820 }, hasTouch: true });
    page.setDefaultTimeout(7500);
    const errors = [];
    let loads = 0;
    page.on("pageerror", error => errors.push(error.message));
    await page.route("http://console.test/**", async route => {
      const file = new URL(route.request().url()).pathname;
      if (file === "/") return route.fulfill({ contentType: "text/html", body: html });
      if (file === "/api/state") {
        loads += 1;
        return route.fulfill({ json: { localId: nodes[0].id, nodes, samples, events: [], fleetAt: now } });
      }
      if (file.startsWith("/style/")) {
        return route.fulfill({ response: await page.request.get((process.env.STYLE_HOST || "http://127.0.0.1:7820") + file) });
      }
      return route.fulfill({ status: 404 });
    });
    await page.goto("http://console.test/#token=fixture");
    const plot = page.locator("[data-chart-plot]");
    const tooltip = plot.locator(".telemetry-tooltip");
    await page.getByLabel("Time range").selectOption("day");
    await plot.locator("polyline[points]").first().waitFor({ state: "attached" });
    assert.equal(await plot.locator("[data-chart-line]").count(), 2);
    assert.equal(await plot.locator("polyline").count(), 4);
    await plot.focus();
    await plot.press("Home");
    assert.match(await tooltip.innerText(), /alpha[\s\S]*15%/);
    await plot.press("ArrowRight");
    assert.match(await tooltip.innerText(), /alpha[\s\S]*19%/);
    await plot.press("ArrowDown");
    assert.match(await tooltip.innerText(), /beta[\s\S]*64%/);
    const before = loads;
    await page.waitForFunction(() => document.activeElement.matches("[data-chart-plot]"));
    await new Promise(resolve => setTimeout(resolve, 5200));
    assert.ok(loads > before);
    assert.equal(await plot.evaluate(element => element === document.activeElement), true);
    assert.match(await tooltip.innerText(), /beta[\s\S]*64%/);
    await plot.press("Escape");
    assert.equal(await tooltip.isVisible(), false);
    const beta = page.locator(".telemetry-legend").getByRole("button", { name: "beta", exact: true });
    await beta.click();
    assert.equal(await beta.getAttribute("aria-pressed"), "false");
    assert.equal(await plot.locator("[data-chart-line]").count(), 1);
    const coords = await plot.locator("polyline").last().evaluate(line => {
      const point = line.points.getItem(line.points.numberOfItems - 1);
      const rect = line.ownerSVGElement.getBoundingClientRect();
      return [rect.left + point.x, rect.top + point.y];
    });
    await page.mouse.move(...coords);
    await tooltip.waitFor();
    assert.match(await tooltip.innerText(), /alpha[\s\S]*23%/);
    await page.setViewportSize({ width: 390, height: 770 });
    await plot.scrollIntoViewIfNeeded();
    await page.waitForFunction(() => {
      const line = document.querySelector("[data-chart-plot] polyline");
      return line && line.points.getItem(line.points.numberOfItems - 1).x <= line.ownerSVGElement.getBoundingClientRect().width;
    });
    const mobile = await plot.locator("polyline").last().evaluate(line => {
      const point = line.points.getItem(line.points.numberOfItems - 1);
      const rect = line.ownerSVGElement.getBoundingClientRect();
      return [rect.left + point.x, rect.top + point.y];
    });
    await page.touchscreen.tap(...mobile);
    await tooltip.waitFor();
    assert.match(await tooltip.innerText(), /alpha[\s\S]*23%/);
    await page.getByLabel("Metric").selectOption("power");
    await page.getByRole("img", { name: "Power" }).waitFor();
    await page.getByLabel("Time range").selectOption("hour");
    const line = await plot.locator("polyline").getAttribute("points");
    assert.equal(line.trim().split(" ").length, 2);
    const horizontalSpan = await plot.locator("polyline").evaluate(line => line.points.getItem(1).x - line.points.getItem(0).x);
    assert.ok(horizontalSpan > 35);
    assert.deepEqual(errors, []);
    console.log("Chart keyboard, refresh, series toggles, cursor, touch and range passed");
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
