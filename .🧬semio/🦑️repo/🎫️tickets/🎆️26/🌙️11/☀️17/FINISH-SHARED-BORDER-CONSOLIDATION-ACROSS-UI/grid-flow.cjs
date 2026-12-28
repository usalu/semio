const fs = require("node:fs");
const ts = require("typescript");
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/";
const read = file => fs.readFileSync(root + file, "utf8");
const flows = JSON.parse(read("🧪️tests/📊️table-picks/flow.json"));
function rules(path) {
  const source = ts.createSourceFile(path, read(path), ts.ScriptTarget.Latest, true);
  const names = new Set(["tableInlineSignV1", "scrollTableCellV1", "tableWindowScrollLeftForColumnV1", "tableWindowScrollTopForRowV1", "tableColumnWindowRequestV1", "treeWindowAttributeNumber", "tableColumnWindowRequestsUnder"]);
  const selected = source.statements.filter(node => ts.isFunctionDeclaration(node) ? names.has(node.name?.text) : ts.isVariableStatement(node) && node.getText().includes("const TABLE_COLUMN_WINDOW_"));
  return ts.transpileModule(selected.map(node => node.getText().replace(/^export /, "")).join("\n"), {compilerOptions: {target:ts.ScriptTarget.ESNext}}).outputText;
}
async function run() {
  const browser = await chromium.launch({channel:"chromium",headless:true});
  try {
    for (const deviceScaleFactor of [1,1.5,2]) {
      const page = await browser.newPage({deviceScaleFactor});
      await page.addScriptTag({content:rules("🪟️tree-windows/🟦️.ts")+rules("📊️table-window/🟦️.ts")});
      for (const flow of flows) {
        const result = await page.evaluate(({direction}) => {
          document.body.innerHTML = '<div data-slot="table-window-scroll" style="overflow:auto;width:384px;height:96px;scroll-padding-inline-start:192px"><div data-tree-window-axis="column" data-tree-window-total="30" data-tree-window-key="cols" style="display:grid;grid-template-columns:repeat(30,192px);width:max-content"></div></div>';
          const port = document.body.firstElementChild, row = port.firstElementChild;
          port.dir = direction;
          for(let i=0;i<30;i++) row.appendChild(document.createElement("div")).textContent = i;
          row.firstElementChild.style.cssText="position:sticky;inset-inline-start:0;background:white";
          return [2,17,29,4].map(column => {
            const cell = row.children[column], before = port.scrollLeft;
            cell.scrollIntoView({inline:"nearest",block:"nearest"});
            const expected = port.scrollLeft;
            port.scrollLeft = before;
            scrollTableCellV1(port,0,column,24,0,1);
            const pinned = row.firstElementChild.getBoundingClientRect(), selected = cell.getBoundingClientRect();
            const report = tableColumnWindowRequestsUnder(document.body)[0];
            return {expected,actual:port.scrollLeft,gap:direction==="rtl"?pinned.left-selected.right:selected.left-pinned.right,served:report.offset<=column && column<report.offset+report.rows};
          });
        },flow);
        assert.equal(result[0].actual,flow.scroll);
        for (const test of result) {
          assert.equal(test.actual,test.expected);
          assert.equal(test.gap,0);
          assert(test.served);
        }
      }
      await page.close();
    }
    console.log("Chromium verified 24 sticky, scroll and projection cases");
  } finally { await browser.close(); }
}
run().catch(error=>{console.error(error);process.exitCode=1;});
