const assert = require("node:assert/strict");
const { chromium } = require("playwright");

(async () => {
  const browser = await chromium.launch({channel: "chrome"});
  try {
    const page = await browser.newPage({viewport: {width: 1195, height: 682}});
    await page.addInitScript(() => localStorage.setItem("semio.staffage.v1", JSON.stringify({version: 1, state: {preferences: {language: "en", motion: "reduced"}, playground: {timelineS: 3600, placements: Array.from({length: 18}, (_, i) => ({id: "p" + i, asset: "walking-commuter", xM: i / 2}))}}})));
    await page.goto(process.argv[2] + "/#/playground", {waitUntil: "domcontentloaded"});
    const pane = page.getByRole("region", {name: "Placement tracks"});
    await pane.waitFor();
    await pane.scrollIntoViewIfNeeded();
    const layout = await pane.evaluate(async el => {
      const ruler = el.querySelector("[data-timeline-ruler]");
      const before = ruler.getBoundingClientRect().top;
      el.scrollTop = el.scrollHeight;
      await new Promise(requestAnimationFrame);
      const ticks = [...ruler.querySelectorAll(":scope > div > span")].map(tick => tick.getBoundingClientRect());
      return {scroll: el.scrollTop, drift: ruler.getBoundingClientRect().top - before, visible: el.clientHeight, content: el.scrollHeight, ticks: ticks.length, overlap: ticks.some((tick,i) => i && tick.left < ticks[i-1].right)};
    });
    console.log(layout);
    assert(layout.scroll > 0 && Math.abs(layout.drift) < 1 && !layout.overlap);
  } finally {
    await browser.close();
  }
})().catch(error => {console.error(error); process.exitCode = 1;});
