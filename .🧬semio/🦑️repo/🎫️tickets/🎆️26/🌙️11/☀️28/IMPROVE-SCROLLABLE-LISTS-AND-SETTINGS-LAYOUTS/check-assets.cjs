const assert = require("node:assert/strict");
const { chromium } = require("playwright");
(async () => {
  const browser = await chromium.launch({ channel: "chrome", headless: true });
  try {
    for (const [width, height, route] of [[390, 800, "humans"], [844, 390, "humans"], [1280, 720, "all"], [900, 500, "humans"]]) {
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: width < 1000 });
      page.on("pageerror", error => console.warn("Browser:", error.message.slice(0, 150)));
      await page.addInitScript(() => localStorage.setItem("semio.staffage.v1", JSON.stringify({ version: 1, state: { preferences: { language: "en" } } })));
      await page.goto(process.argv[2] + "/#/" + route, { waitUntil: "domcontentloaded" });
      const frame = page.locator('[data-page="' + (route === "all" ? "all" : "category:" + route) + '"]').first();
      const layered = width === 900;
      const owner = frame.locator(layered ? ".staffage-grid" : "[data-staffage-results]").first();
      await owner.locator(layered ? ".staffage-cell" : "li").first().waitFor({ timeout: 90000 });
      const layout = await owner.evaluate(el => {
        const search = el.closest("[data-page]").querySelector('input[type="search"]');
        const top = search.getBoundingClientRect().top;
        el.scrollTop = el.scrollHeight;
        return { viewport: el.clientHeight, content: el.scrollHeight, scroll: el.scrollTop, documentScroll: document.scrollingElement.scrollTop, toolbarMoved: search.getBoundingClientRect().top !== top, width: el.clientWidth, contentWidth: el.scrollWidth };
      });
      console.log(width, height, route, layout);
      assert(layout.viewport > 50 && layout.scroll > 0 && !layout.toolbarMoved && layout.documentScroll === 0 && layout.width === layout.contentWidth);
      await frame.getByRole("button", { name: "Filters", exact: true }).click();
      const tools = frame.locator(".staffage-results-tools").first();
      const expanded = await tools.evaluate(el => ({ visible: el.clientHeight, total: el.scrollHeight, width: el.clientWidth, contentWidth: el.scrollWidth }));
      const remaining = await owner.evaluate(el => el.clientHeight);
      console.log("Expanded", expanded, "results", remaining);
      assert(expanded.visible > 0 && expanded.width === expanded.contentWidth && remaining > 50);
      await page.close();
    }
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
