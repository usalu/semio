const assert = require("node:assert/strict");
const { chromium } = require("playwright");
(async () => {
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    for (const [width,height] of [[1280,720],[1280,950],[390,800],[844,390]]) {
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: width < 900 });
      await page.addInitScript(language => localStorage.setItem("semio.staffage.v1", JSON.stringify({ version: 1, state: { preferences: { language } } })), width === 844 ? "de" : "en");
      await page.goto(process.argv[2] + "/#/playground");
      const frame = page.locator('[data-page="playground"]').first();
      const stage = frame.locator("[data-stage]").first();
      await stage.waitFor();
      const box = await stage.boundingBox();
      console.log({ width, height, stageHeight: box.height, stageBottom: box.y + box.height });
      assert(box.height >= (width > 500 ? height * 0.37 : 160) && box.y + box.height <= height + 1);
      const aside = frame.getByRole("complementary", { name: "Assets" });
      const picker = aside.getByRole("region", { name: "Assets" });
      await picker.getByRole("button").first().waitFor({timeout: 120000});
      await picker.scrollIntoViewIfNeeded();
      const metrics = await picker.evaluate(el => {
        const input = el.parentElement.querySelector("input");
        const before = input.getBoundingClientRect().top;
        el.scrollTop = el.scrollHeight;
        return { listHeight: el.clientHeight, scroll: el.scrollTop, width: el.clientWidth, contentWidth: el.scrollWidth, searchMoved: input.getBoundingClientRect().top !== before };
      });
      console.log(metrics);
      assert(metrics.listHeight >= 44 && metrics.scroll > 0 && !metrics.searchMoved && metrics.contentWidth === metrics.width);
      const next = aside.getByRole("button", { name: width === 844 ? "Nächste Seite" : "Next page" });
      await next.waitFor({ timeout: 90000 });
      const target = await next.boundingBox();
      if (width < 900) assert(target.width >= 44 && target.height >= 44);
      const first = await picker.getByRole("button").first().getAttribute("aria-label");
      await next.click({ timeout: 6000 });
      assert.notEqual(await picker.getByRole("button").first().getAttribute("aria-label"), first);
      if (width === 390 || height === 950) {
        await frame.locator('[data-tab="model"]').click();
        const canvas = frame.locator("[data-model-canvas]");
        await canvas.waitFor();
        const model = await frame.locator('[data-stage="model"]').boundingBox();
        const drawing = await canvas.boundingBox();
        console.log("3D stage", model.height, "canvas", drawing.height);
        assert(drawing.height >= 96 && drawing.height < model.height);
      }
      await page.close();
    }
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode=1; });
