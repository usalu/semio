const fs = require("node:fs");
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const css = fs.readFileSync("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css", "utf8");
const rules = css.slice(css.indexOf(".window-frame-content-plane {"), css.indexOf("/* #endregion 🌊️FrameContentFlow"));
(async () => {
  const browser = await chromium.launch({channel: process.env.CHROME_CHANNEL || "chromium"});
  try {
    const page = await browser.newPage();
    for (const row of require(require("node:path").resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧪️tests/dock-content.cases.json"))) {
      const marker = row.layout === "scroll" ? 'data-slot="window-dead-line-scroll"' : 'data-window-content-layout="' + row.layout + '"';
      await page.setContent(`<style>*{box-sizing:border-box}body{margin:0} main{position:relative;width:240px;height:180px;--window-frame-top-clearance:24px;--window-frame-bottom-clearance:18px} section,article,aside,header{height:100%;min-height:0;display:flex;flex-direction:column} article,aside,header{position:relative} header{flex:1} ${rules}</style>
        <main><section class="window-frame-content-plane" data-slot="mode-dock-stack-body"><section role="tabpanel" data-dock-window-host><article data-slot="window"><aside data-slot="window-body"><header data-slot="pane-host-root"><div ${marker}></div></header></aside></article></section></section></main>`);
      const bounds = await page.locator('[data-slot="pane-host-root"]').boundingBox();
      const win = await page.locator('[data-slot="window"]').boundingBox();
      assert.deepEqual([win.y, win.height], [0, 180], row.layout + " window");
      assert.deepEqual([bounds.y, 180 - bounds.y - bounds.height], [row.start, row.end], row.layout);
    }
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
