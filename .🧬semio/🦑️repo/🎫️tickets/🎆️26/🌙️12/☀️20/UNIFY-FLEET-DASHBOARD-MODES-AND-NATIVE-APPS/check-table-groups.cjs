const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const {JSDOM} = require("jsdom");
const groupBy = require("lodash/groupBy");

const source = readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/tables.js","utf8");
const dom = new JSDOM('<div id="view"></div><button id="selection-menu"></button>',{
  runScripts:"outside-only",url:"https://dashboard.test/"
});
const {window} = dom;
const $ = selector=>window.document.querySelector(selector);
Object.assign(window,{
  $,lang:"en",view:"sessions",t:key=>key,textPair:(en,de)=>window.lang==="de"?de:en,number:String,
  ResizeObserver:class { observe(){} disconnect(){} }
});
const {table,mountTables,columnMenu,tableSettings} = window.eval(source + "\n;({table,mountTables,columnMenu,tableSettings})");
const rows = [["Kiro","Studio"],["Codex","Studio"],["Droid","Mini"]];
let grid;
function mount(data) {
  $("#view").innerHTML = table("sessions",["program","machine"],data);
  mountTables();
  grid = $("[data-grid]");
}
function action(label) {
  const item = columnMenu(grid).find(item=>item[0]===label);
  assert.ok(item,label);
  item[1]();
}
function groups() {
  const result = {};
  let title;
  for (const row of grid.tBodies[0].rows) {
    if (row.hasAttribute("data-group-row")) {
      title = row.querySelector("button").dataset.groupToggle;
      result[title] = [];
    } else result[title].push(row.querySelector('[data-column="program"]').textContent);
  }
  return result;
}

mount(rows);
$('[data-sort="program"]').click();
assert.ok(columnMenu(grid,"machine").some(item=>item[0]==="Group by machine"));
$("[data-columns]").click();
[...window.document.querySelectorAll("#context-actions button")].find(button=>button.textContent==="Group by machine").click();
const sorted = [...rows].sort(([left],[right])=>left.localeCompare(right));
assert.deepEqual(groups(),Object.fromEntries(Object.entries(groupBy(sorted,row=>row[1])).map(([key,rows])=>[key,rows.map(([program])=>program)])));
action("machine");
assert.equal($("[data-group-row] td").colSpan,2);
assert.deepEqual(groups(),{Studio:["Codex","Kiro"],Mini:["Droid"]});
const studio = $('[data-group-toggle="Studio"]');
studio.focus();
studio.click();
assert.equal(window.document.activeElement,studio);
assert.equal(studio.getAttribute("aria-expanded"),"false");
assert.equal(grid.querySelectorAll("[data-group-hidden]").length,2);
mount([...rows,["Droid","Studio"]]);
assert.equal(grid.querySelectorAll("[data-group-hidden]").length,3);
assert.match($('[data-group-toggle="Studio"]').getAttribute("aria-label"),/3 rows$/);
action("Collapse all groups");
assert.equal(grid.querySelectorAll("[data-group-hidden]").length,4);
action("Expand all groups");
assert.equal(grid.querySelectorAll("[data-group-hidden]").length,0);
tableSettings.clear();
mount(rows);
assert.ok($('[data-group-toggle="Studio"]'));
$('[data-sort="program"]').click();
action("Remove grouping");
assert.deepEqual([...grid.tBodies[0].rows].map(row=>row.cells[0].textContent),["Codex","Droid","Kiro"]);
window.lang="de";
assert.ok(columnMenu(grid,"machine").some(item=>item[0]==="Gruppieren nach machine"));
dom.window.close();
