const {readFileSync} = require("node:fs");
const assert = require("node:assert/strict");
const {chromium} = require("playwright");

(async () => {
  const css = readFileSync("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css", "utf8");
  const browser = await chromium.launch({channel: "chrome"});
  try {
    const page = await browser.newPage();
    await page.setContent(`<style>
      @layer utilities { .spaced {gap: 6px} }
      .box {display:flex; width:120px;}
      .vertical {flex-direction:column;}
      .wrap {flex-wrap:wrap;width:70px;}
      .box button {width:40px;height:24px;box-sizing:border-box;}
      .space {flex:1 1 0}
    </style>`);
    await page.addStyleTag({content:css});
    const metrics = await page.evaluate(() => {
      const measure = (layout, filler) => {
        const row = document.body.appendChild(document.createElement("div"));
        row.setAttribute("data-shared-border-cells", "");
        row.className = "box spaced " + layout;
        row.innerHTML = '<button data-shared-border-cell>A</button>' + (filler ? '<i class="space"></i>' : "") + '<button data-shared-border-cell>B</button>';
        const [a,b] = [...row.querySelectorAll("button")].map(el => el.getBoundingClientRect());
        if (filler) return row.querySelector(".space").getBoundingClientRect().width;
        return layout === "" ? b.left-a.right : b.top-a.bottom;
      };
      return [measure("", false), measure("vertical", false), measure("wrap", false), measure("", true)];
    });
    assert.deepEqual(metrics, [0, 0, 0, 40]);
    console.log("Shared horizontal, vertical and wrapped cells meet. The flexible spacer receives all 40 spare pixels.");
  } finally {await browser.close();}
})().catch(error => {console.error(error);process.exitCode = 1;});
