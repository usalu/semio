const assert = require("node:assert/strict");
const fixture = require("./coordinator-links.json");
const css = require("node:fs").readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🖼️shell/🎨️.css", "utf8");
(async () => {
  const browser = await require("playwright").chromium.launch({channel:"chromium",args:["--disable-gpu"]});
  try {
    const page = await browser.newPage();
    await page.setContent('<style>'+css+'</style><header style="--repo-border:grey"><nav>'+fixture.controls.map(l=>'<a href="#">'+l+'</a>').join("")+'</nav></header>');
    for (const width of fixture.widths) {
      await page.setViewportSize({width,height:160});
      const [gap,edge] = await page.evaluate(()=>{
        const [a,b]=document.links;
        return [b.offsetLeft-a.offsetLeft-a.offsetWidth,parseFloat(getComputedStyle(b).borderInlineStartWidth)+parseFloat(getComputedStyle(a).borderInlineEndWidth)];
      });
      assert.deepEqual([gap,edge],[fixture.gap,fixture.edge]);
      await page.locator("nav a").first().focus();
      await page.keyboard.press("Tab");
      assert.equal(await page.evaluate(()=>document.activeElement.textContent),fixture.controls[1]);
      await page.evaluate(()=>document.activeElement.blur());
    }
  } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1;});
