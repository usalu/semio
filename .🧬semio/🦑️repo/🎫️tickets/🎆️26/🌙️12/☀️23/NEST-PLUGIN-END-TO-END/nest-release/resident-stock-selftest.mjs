import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectResidentStock, ResidentStockInconclusive } from "./resident-stock-observation.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode, dimension = "3d", kind = "part") {
  const entity = kind === "part" ? "part" : dimension === "2d" ? "stock" : "container";
  const page = await browser.newPage();
  page.setDefaultTimeout(500);
  await page.setContent(`<!doctype html>
    <button id="tool">Tool runs</button><button id="artifact">Artifact</button><button id="inspection">Inspection</button>
    <div id="run" hidden><button id="start" data-ui-node-key="framework.toolRun.ready.toolRunStart">Start</button><span data-ui-node-key="framework.toolRun.ready.status">Ready</span><span data-ui-node-key="framework.toolRun.6.status">Complete, ready to finalize</span></div>
    <div id="tree" hidden><div data-ui-node-key="nest-nest${dimension}-artifact.add-${entity}" id="add"><span>Add ${entity}</span></div><div id="part" data-ui-node-key="${entity}:${entity}-1" hidden><span data-slot="tree-label">${entity}-1</span></div></div>
    <div id="panel" hidden><div id="rules"><input data-ui-node-key="nest-nest${dimension}-inspector.stallRounds.control"><input data-ui-node-key="nest-nest${dimension}-inspector.workLimit.control"></div><input data-ui-node-key="nest-nest${dimension}-inspector.label.control" value=""><button id="delete" data-ui-node-key="nest-nest${dimension}-inspector.delete-${entity}" hidden><span>Delete ${entity}</span></button></div>
    <script>
      let selected=false;const run=document.querySelector('#run'),tree=document.querySelector('#tree'),panel=document.querySelector('#panel'),part=document.querySelector('#part');
      let status;
      function show(which){run.hidden=which!=='run';tree.hidden=which!=='tree';panel.hidden=which!=='panel';document.querySelector('#rules').hidden=selected;document.querySelector('#delete').hidden=!selected}
      document.querySelector('#tool').onclick=()=>show('run');document.querySelector('#artifact').onclick=()=>show('tree');document.querySelector('#inspection').onclick=()=>show('panel');
      document.querySelector('#start').onclick=e=>{e.target.hidden=true;status=document.createElement('span');status.id='status';status.dataset.uiNodeKey='framework.toolRun.7.status';status.textContent='Running · Compressing';run.append(status);if('${mode}'==='complete')status.textContent='Complete, ready to finalize';if('${mode}'==='paused')status.textContent='Paused'};
      document.querySelector('#add').onclick=()=>{part.hidden=false;if('${mode}'==='finish-after-add')status.textContent='Finalizing'};
      part.onclick=()=>{selected=true};document.querySelector('#delete').onclick=()=>{part.hidden=true;selected=false;if('${mode}'==='finish-after-delete')status.textContent='Finalized'};
    </script>`);
  try { return await inspectResidentStock(page, { startupTimeout: 500, dimension, kind }); } finally { await page.close(); }
}
try {
  const result = await synthetic("running");
  assert.equal(result.outcome, "passed");
  assert.equal(result.runStatusKey, "framework.toolRun.7.status");
  assert.deepEqual(result.settings, { stallRounds: "10000", workLimit: "1000000" });
  assert.deepEqual(result.samples.map((sample) => sample.label), ["before add", "after add", "after delete"]);
  for (const dimension of ["2d", "3d"]) {
    const part = await synthetic("running", dimension, "part");
    assert.equal(part.item, "part-1");
    const stock = await synthetic("running", dimension, "stock");
    assert.equal(stock.item, dimension === "2d" ? "stock-1" : "container-1");
    assert.deepEqual(stock.samples.map(sample => sample.label), ["before add", "after add", "after delete"]);
    for (const mode of ["complete", "finish-after-add", "finish-after-delete"]) await assert.rejects(() => synthetic(mode, dimension, "stock"), (error) => error instanceof ResidentStockInconclusive);
  }
  await assert.rejects(() => synthetic("paused"), (error) => error instanceof assert.AssertionError);
  console.log("Resident stock observation passed synthetic running, completion, and paused cases; application behavior remains untested.");
} finally { await browser.close(); }
