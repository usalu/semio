const assert = require("node:assert/strict");
const { chromium } = require("playwright");

async function measure(page, width, height) {
  await page.setViewportSize({ width, height });
  await page.goto((process.argv[2] || "http://127.0.0.1:6071") + "/#/playground", {waitUntil:"domcontentloaded"});
  const frame = page.locator("[data-page=playground]").filter({has:page.locator("[data-tab]")}).first();
  const card = frame.locator('aside button[aria-label$="auf die Standlinie stellen"]').first();
  await card.waitFor({timeout:90000});
  const metrics = await card.evaluate(button => {
    const frame = button.closest("[data-page]");
    const pane = frame.getBoundingClientRect(), stage = frame.querySelector("[data-stage]").getBoundingClientRect();
    const aside = button.closest("aside"), search = aside.querySelector("input[type=search]");
    let list = button.parentElement;
    while (list && list !== frame && !(list.scrollHeight > list.clientHeight+4 && /auto|scroll/.test(getComputedStyle(list).overflowY))) list = list.parentElement;
    const top = search.getBoundingClientRect().top;
    if (list) list.scrollTop = list.scrollHeight;
    list?.focus({preventScroll:true});
    const overlay = list?.querySelector('input[role=scrollbar]');
    const css = list && getComputedStyle(list);
    const gutter = list && list.offsetWidth-list.clientWidth-parseFloat(css.borderLeftWidth)-parseFloat(css.borderRightWidth);
    return {
      visibleScrollbar: gutter > 0 || !!overlay && overlay.getBoundingClientRect().height >= 24,
      highlightedPicker: getComputedStyle(aside).outlineStyle !== "none",
      stageVisible: Math.floor(Math.min(pane.bottom,stage.bottom,innerHeight)-Math.max(pane.top,stage.top)),
      stageHeight: Math.floor(stage.height),
      paletteViewport: list?.clientHeight, paletteContent: list?.scrollHeight,
      paletteOwnsScroll: !!list && aside.contains(list) && list.scrollTop>4 && top===search.getBoundingClientRect().top,
      clippedHorizontally: frame.scrollWidth>frame.clientWidth+1 || !!list && list.scrollWidth>list.clientWidth+1,
    };
  });
  const picker = frame.locator("aside");
  const next = picker.getByRole("button", {name:"Nächste Seite"});
  const region = picker.getByRole("region");
  await next.waitFor();
  const first = await card.getAttribute("aria-label");
  await next.click({timeout:8000});
  await page.waitForFunction(initial => document.querySelector('aside [role="region"] button')?.getAttribute("aria-label") !== initial, first);
  assert.equal(await region.evaluate(el => el.scrollTop),0,"new palette page starts at its first row");
  await picker.getByRole("button", {name:"Vorherige Seite"}).click();
  return metrics;
}

(async () => {
  const browser = await chromium.launch({channel:"chrome"});
  const failed = [];
  try {
    for (const [width,height] of [[1280,720],[390,800],[844,390]]) {
      const page = await browser.newPage({hasTouch:width < 1000});
      try {
        await page.addInitScript(() => localStorage.setItem("semio.staffage.v1", JSON.stringify({version:1,state:{preferences:{language:"de"}}})));
        const result = await measure(page,width,height);
        console.log(width,height,result);
        assert(result.stageVisible>=60 && result.paletteViewport>=44 && result.visibleScrollbar && result.highlightedPicker && result.paletteOwnsScroll && !result.clippedHorizontally);
      } catch (error) {failed.push({width,height,message:error.message});}
      finally {await page.close();}
    }
  } finally {await browser.close();}
  assert.deepEqual(failed,[]);
})().catch(error=>{console.error(error);process.exitCode=1});
