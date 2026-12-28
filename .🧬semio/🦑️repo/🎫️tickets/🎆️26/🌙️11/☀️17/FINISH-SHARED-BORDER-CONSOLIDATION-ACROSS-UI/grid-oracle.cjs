const fs = require("node:fs");
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const rows = fs.readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/viewport.tsv", "utf8").trim().split("\n").slice(1).map(row => row.split("\t").map(Number));
async function run() {
  const browser = await chromium.launch({ channel: "chromium", headless: true });
  try {
    const page = await browser.newPage();
    for (const [index,total,pitch,size,fixed,before,after] of rows) {
      const actual = await page.evaluate(({index,total,pitch,size,fixed,before}) => {
        const view = document.createElement("div");
        Object.assign(view.style, { height: size+"px", overflow: "auto", scrollPaddingTop: fixed*pitch+"px" });
        for (let i=0;i<total;i++) {
          const row = document.createElement("div");
          row.style.height = pitch+"px";
          if (i<fixed) Object.assign(row.style, { position:"sticky", top:i*pitch+"px" });
          view.append(row);
        }
        document.body.replaceChildren(view);
        view.scrollTop = before;
        const row = view.children[index];
        const rect = row.getBoundingClientRect();
        const frame = view.getBoundingClientRect();
        if (rect.top < frame.top || rect.bottom > frame.bottom || (index>=fixed && rect.top < frame.top+fixed*pitch)) row.scrollIntoView({block:"nearest"});
        return view.scrollTop;
      },{index,total,pitch,size,fixed,before});
      assert.equal(actual,after,"index "+index);
    }
    console.log("Chromium verified",rows.length,"viewport cases");
  } finally { await browser.close(); }
}
run().catch(error => { console.error(error); process.exitCode = 1; });
