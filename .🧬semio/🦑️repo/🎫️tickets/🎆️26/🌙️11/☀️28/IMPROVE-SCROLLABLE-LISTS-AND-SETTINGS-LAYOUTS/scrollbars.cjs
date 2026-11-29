const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({channel: process.env.BROWSER_CHANNEL || "chrome"});
  try {
    for (const [width, height, touch] of [[1280,720,false],[390,800,true],[844,390,false]]) {
      const page = await browser.newPage({viewport:{width,height},hasTouch:touch,reducedMotion:"reduce"});
      await page.addInitScript(() => localStorage.setItem("semio.staffage.v1", JSON.stringify({version:1,state:{preferences:{language:"en"}}})));
      await page.goto(new URL("#/all",process.argv[2]).href,{waitUntil:"domcontentloaded"});
      const pane = page.locator('[data-page="all"]:visible [data-staffage-results][data-scroll-overflow]').first();
      await pane.waitFor({timeout:90000});
      const box = await pane.boundingBox();
      const parent = pane.locator("..");
      await pane.focus();
      assert.equal(await parent.evaluate(el => getComputedStyle(el).outlineStyle),"solid");
      const bar = await pane.evaluate(el => ({
        nativeWidth: el.offsetWidth - el.clientWidth,
        overlay: !!el.querySelector(":scope > [data-scroll-overlay]"),
        thumbWidth: el.querySelector(":scope > [data-scroll-overlay] > input")?.getBoundingClientRect().width,
        reserved: parseFloat(getComputedStyle(el.querySelector(":scope > [data-scroll-content]")).paddingInlineEnd),
        thumb: getComputedStyle(el,"::-webkit-scrollbar-thumb").backgroundColor,
        track: getComputedStyle(el,"::-webkit-scrollbar-track").backgroundColor,
        paneWidth: el.clientWidth, contentWidth:el.scrollWidth
      }));
      assert.ok(bar.nativeWidth > 0 || bar.overlay,JSON.stringify(bar));
      if (!bar.overlay) assert.notEqual(bar.thumb,bar.track);
      else assert.ok(bar.thumbWidth <= bar.reserved,JSON.stringify(bar));
      await page.mouse.move(box.x + box.width - 6, box.y + 9);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width - 6, box.y + box.height * .65,{steps:8});
      await page.mouse.up();
      await page.waitForFunction(el => el.scrollTop > 0, await pane.elementHandle(),{timeout:3000});
      await page.mouse.move(1,1);
      await pane.evaluate(el => { document.activeElement.blur(); el.scrollTop = 0; });
      await page.waitForTimeout(600);
      const quiet = await parent.evaluate(el => getComputedStyle(el).outlineStyle);
      assert.notEqual(quiet,"solid");
      await page.mouse.move(box.x + 20,box.y + 20);
      const owner = await pane.elementHandle();
      await Promise.all([
        page.waitForFunction(el => el.hasAttribute("data-scroll-active") && getComputedStyle(el.parentElement).outlineStyle === "solid", owner),
        page.mouse.wheel(0,90)
      ]);
      console.log(JSON.stringify({width,height,touch,...bar}));
      await page.close();
    }
  } finally { await browser.close(); }
})().catch(e=>{console.error(e);process.exitCode=1;});
