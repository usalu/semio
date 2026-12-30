const path = require("node:path"), fs = require("node:fs"), assert = require("node:assert/strict");
const dir = path.resolve("✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic");
const cases = require(path.join(dir, "layout.fixture.json"));
(async () => {
  const browser = await require("playwright").chromium.launch({channel:"chromium",args:["--disable-gpu"]});
  try {
    for (const locale of cases.languages) {
      const page = await browser.newPage({locale});
      page.on("pageerror", e => console.error(e.message));
      await page.route("**/*", route => {
        const name = path.basename(new URL(route.request().url()).pathname);
        const file = path.join(dir,name);
        return name && fs.existsSync(file) ? route.fulfill({path:file,contentType:name.endsWith(".mjs")?"text/javascript":undefined}) : route.abort();
      });
      await page.goto("http://localhost/index.html");
      await page.waitForSelector(".tabs",{timeout:5000});
      for (const width of cases.widths) {
        await page.setViewportSize({width,height:cases.height});
        await page.evaluate(() => document.activeElement.blur());
        const data = await page.evaluate(c => {
          const all = s => [...document.querySelectorAll(s)];
          const gaps = c.flush.filter(s=>all(s).some(e=>[getComputedStyle(e).columnGap,getComputedStyle(e).rowGap].some(v=>parseFloat(v)>0)));
          const clipped = all(c.scroll.join(",")).filter(e=>e.scrollWidth>e.clientWidth+1 && getComputedStyle(e).overflowX!=="auto").length;
          const panes = all(c.panes.join(",")).filter(e=>getComputedStyle(e).overflowY==="auto").length;
          return {gaps,clipped,panes,overflow:document.documentElement.scrollWidth-innerWidth,lang:document.documentElement.lang};
        },cases);
        await page.evaluate(() => {
          for (const bar of document.querySelectorAll(".tabs,.actions,.coverage-controls")) {
            const cells = [...bar.children];
            for (let i=1;i<cells.length;i++) {
              const left = cells[i-1], right = cells[i];
              if (right.getBoundingClientRect().top > left.getBoundingClientRect().bottom - 0.1) {
                const above = cells[i-2];
                if (!above || Math.abs(right.getBoundingClientRect().top-above.getBoundingClientRect().bottom)>0.1 || parseFloat(getComputedStyle(right).borderBlockStartWidth)!==1) throw Error("row edge");
                continue;
              }
              const edge = parseFloat(getComputedStyle(left).borderInlineEndWidth)+parseFloat(getComputedStyle(right).borderInlineStartWidth);
              const gap = right.getBoundingClientRect().left-left.getBoundingClientRect().right;
              if (edge!==1 || Math.abs(gap)>0.1) throw Error([bar.className,edge,gap].join(" "));
            }
          }
        });
        await page.evaluate(() => {
          const cells = [...document.querySelectorAll(".profile-band")];
          if (cells.length !== 6) throw Error("missing octave controls");
          if (!cells[0].closest('[role="group"][aria-label]')) throw Error("missing octave group");
          for (const [i,cell] of cells.entries()) {
            cell.click();
            if (document.activeElement?.dataset.path!=="boundary."+i || cell.getAttribute("aria-pressed")!=="true") throw Error("octave focus "+i);
            const box = cell.getBoundingClientRect();
            if (!box.width || cell.scrollWidth > cell.clientWidth + 1) throw Error("clipped octave label");
            const before = cells.slice(0,i).reverse();
            const left = before.find(other=>other.getBoundingClientRect().top===box.top);
            const above = before.find(other=>other.getBoundingClientRect().left===box.left);
            for (const [other,start,end] of [[left,"Left","Right"],[above,"Top","Bottom"]]) {
              if (!other) continue;
              const edge = parseFloat(getComputedStyle(cell)["border"+start+"Width"])+parseFloat(getComputedStyle(other)["border"+end+"Width"]);
              const gap = box[start.toLowerCase()]-other.getBoundingClientRect()[end.toLowerCase()];
              if (edge!==1 || Math.abs(gap)>0.1) throw Error("octave seam "+[i,edge,gap]);
            }
          }
        });
        await page.evaluate(c => {
          for (const key of c.fold) {
            const item = document.querySelector('[data-fold="' + key + '"]');
            if (!item || !item.open) throw Error(key);
            item.querySelector("summary").click();
          }
          document.querySelector("[data-action=view-3d]").click();
        }, cases);
        await page.waitForFunction(() => document.querySelector("[data-fold=dimensions]")?.open === false, null, {timeout:2000});
        await page.evaluate(c => {
          document.querySelector("[data-action=view-plan]").click();
          for (const key of c.fold) document.querySelector('[data-fold="' + key + '"] summary').click();
        }, cases);
        if (width > 1100) {
          const preserved = await page.evaluate(() => {
            const pane = document.querySelector(".main");
            document.querySelector(".band-details").open = true;
            document.querySelector("[data-action=view-3d]").focus();
            pane.scrollTop = 90;
            document.querySelector("[data-action=view-3d]").click();
            return [document.querySelector(".band-details").open, document.querySelector(".main").scrollTop];
          });
          assert.deepEqual(preserved,[true,90]);
          await page.locator("[data-action=view-plan]").click();
        }
        if (locale === "de" && [320,1152].includes(width)) {
          await page.evaluate(() => { window.scrollTo(0,0); document.querySelector(".main").scrollTop=0; });
          await page.screenshot({path:path.join(__dirname,"🗑️generated","acoustic-"+width+".png")});
        }
        console.log(locale,width,JSON.stringify(data));
        assert.ok(await page.locator(".intro .actions").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
        if (data.gaps.length || data.clipped || data.overflow || data.lang!==locale || width>1100 && data.panes!==3) process.exitCode=1;
      }
      await page.close();
    }
  } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1});
