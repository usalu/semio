import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectLiveStockCount, LiveStockCountInconclusive } from "./live-stock-count.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(dimension, mode) {
  const page = await browser.newPage();
  page.setDefaultTimeout(500);
  const part = dimension === "2d" ? ["part:back", "Back panel"] : ["part:carton-fragile", "Glassware carton"];
  const stock = dimension === "2d" ? ["stock:back-board", "HDF board 8 mm"] : ["container:euro-pallet", "Euro pallet 1200 x 800"];
  const window = dimension === "2d" ? "stock" : "containers";
  await page.setContent(`<!doctype html>
    <button id="tool">Tool runs</button><button id="artifact">Artifact</button><button id="inspection" aria-pressed="true">Inspection</button>
    <div id="run" hidden><button id="start">Start</button><span data-ui-node-key="framework.toolRun.6.status">Complete</span></div>
    <div data-slot="mode-dock-tab" data-window-id="nest${dimension}-parts"><button role="tab">Parts</button></div>
    <div data-slot="mode-dock-tab" data-window-id="nest${dimension}-${window}"><button role="tab">Stock</button></div>
    <table><tr id="part-row" data-row-id="${part[0]}"><td>${part[1]}</td><td id="part-count">2</td></tr><tr id="stock-row" data-row-id="${stock[0]}"><td>${stock[1]}</td><td id="stock-count">0/3</td></tr></table>
    <div id="tree" hidden><div data-ui-node-key="${part[0]}"><span data-slot="tree-label">${part[1]}</span></div><div data-ui-node-key="${stock[0]}"><span data-slot="tree-label">${stock[1]}</span></div></div>
    <div id="panel"><input data-ui-node-key="nest-nest${dimension}-inspector.stallRounds.control"><input data-ui-node-key="nest-nest${dimension}-inspector.workLimit.control"><input id="label" data-ui-node-key="nest-nest${dimension}-inspector.label.control" hidden><input id="quantity" data-ui-node-key="nest-nest${dimension}-inspector.quantity.control" hidden></div>
    <script>
      const run=document.querySelector('#run'),tree=document.querySelector('#tree'),panel=document.querySelector('#panel'),label=document.querySelector('#label'),quantity=document.querySelector('#quantity');let status,selected;
      function show(which){run.hidden=which!=='run';tree.hidden=which!=='tree';panel.hidden=which!=='panel';document.querySelector('#inspection').setAttribute('aria-pressed',String(which==='panel'))}
      document.querySelector('#tool').onclick=()=>show('run');document.querySelector('#artifact').onclick=()=>show('tree');document.querySelector('#inspection').onclick=()=>show('panel');
      document.querySelector('#start').onclick=()=>{status=document.createElement('span');status.dataset.uiNodeKey='framework.toolRun.7.status';status.textContent='Running';run.append(status)};
      [document.querySelector('#part-row'),document.querySelector('#stock-row')].forEach((item,index)=>item.onclick=()=>{if(panel.hidden)return;selected=index;document.querySelectorAll('tr[data-row-id]').forEach(row=>row.dataset.active=String(row===item));label.value=index?'${stock[1]}':'${part[1]}';quantity.value=index?document.querySelector('#stock-count').textContent.split('/')[1]:document.querySelector('#part-count').textContent;label.hidden=false;quantity.hidden=false});
      quantity.onkeydown=e=>{if(e.key!=='Enter')return; if('${mode}'==='finish-on-edit'){status.textContent='Finalizing';return} (selected?document.querySelector('#stock-count'):document.querySelector('#part-count')).textContent=selected?'0/'+quantity.value:quantity.value};
    </script>`);
  try { return await inspectLiveStockCount(page, dimension, { startupTimeout: 1000 }); } finally { await page.close(); }
}
try {
  for (const dimension of ["2d", "3d"]) {
    const result = await synthetic(dimension, "running");
    assert.equal(result.runStatusKey, "framework.toolRun.7.status");
    assert.equal(result.outcome, "passed");
    assert.equal(result.edits.length, 2);
    assert.deepEqual(result.edits.map(edit => [edit.original, edit.changed, edit.restored]), [[2, 3, 2], [3, 4, 3]]);
    await assert.rejects(() => synthetic(dimension, "finish-on-edit"), error => error instanceof LiveStockCountInconclusive);
  }
  console.log("Live stock count synthetic checks passed; application behavior remains untested.");
} finally { await browser.close(); }
