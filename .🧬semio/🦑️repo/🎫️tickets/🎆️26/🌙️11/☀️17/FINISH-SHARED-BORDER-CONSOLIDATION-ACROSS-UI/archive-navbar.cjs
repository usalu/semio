const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({channel:"chrome"});
  try {
    for (const [width,height,language] of [[1200,700,"en"],[390,800,"de"]]) {
      const page = await browser.newPage({viewport:{width,height},hasTouch:width<600});
      await page.addInitScript(lang => localStorage.setItem("semio.staffage.v1",JSON.stringify({version:1,state:{preferences:{language:lang,motion:"reduced"}}})),language);
      await page.goto(process.argv[2]+"/#/all",{waitUntil:"domcontentloaded"});
      const home = page.locator("nav [data-staffage-nav-home]:visible");
      await home.waitFor();
      const measure = () => home.evaluate(el => {
        const cells = [...el.parentElement.children].filter(e => e.hasAttribute("data-shared-border-cell") && e.getBoundingClientRect().width > 0);
        const boxes = cells.map(e => e.getBoundingClientRect());
        const nav = el.closest("nav");
        return {count:cells.length,gaps:boxes.slice(1).map((r,i) => r.left-boxes[i].right),overflow:nav.scrollWidth-nav.clientWidth,focusable:cells.every(e=>e.matches("a[href],button"))};
      });
      const metrics = await measure();
      assert(metrics.count >= (width < 600 ? 2 : 6));
      assert(metrics.gaps.every(g => Math.abs(g)<0.5));
      assert(metrics.focusable && metrics.overflow <= 1);
      console.log(width,language,metrics);
      await page.close();
    }
  } finally {await browser.close();}
})().catch(error => {console.error(error);process.exitCode=1;});
