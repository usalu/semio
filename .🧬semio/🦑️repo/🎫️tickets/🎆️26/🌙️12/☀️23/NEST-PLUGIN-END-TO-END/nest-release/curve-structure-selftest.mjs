import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectCurveStructure, CurveStructureInconclusive } from "./curve-structure-observation.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(finish) {
  const page = await browser.newPage(); page.setDefaultTimeout(500);
  await page.setContent(`<!doctype html>
    <button role="tab">Layout</button><button id="artifact">Artifact</button><button id="inspection" aria-pressed="false">Inspection</button><button id="tool">Tool runs</button>
    <div id="tree" hidden><div data-ui-node-key="linear:target"><span data-slot="tree-label">Target</span></div><div data-ui-node-key="linear:copy:long-rail#0"><span data-slot="tree-label">Long</span></div><div data-ui-node-key="linear:copy:short-rail#0"><span data-slot="tree-label">Short</span></div><div data-ui-node-key="linear:copy:short-rail#1"><span data-slot="tree-label">Pinned short</span></div></div>
    <div id="panel" hidden><input id="curve" data-ui-node-key="nest-nest2d-inspector.linearCurve.control" hidden><input id="pin" data-ui-node-key="nest-nest2d-inspector.linear-distance.control" hidden><input id="quantity" data-ui-node-key="nest-nest2d-inspector.linear-group-Quantity.control" hidden></div>
    <div id="run" hidden><span data-ui-node-key="framework.toolRun.7.status" id="status">Running</span></div>
    <script>
      let selected='',curveValue='0,0;600,0;600,400;1000,400',qty='3';const tree=document.querySelector('#tree'),panel=document.querySelector('#panel'),run=document.querySelector('#run'),ins=document.querySelector('#inspection'),curve=document.querySelector('#curve'),pin=document.querySelector('#pin'),quantity=document.querySelector('#quantity'),status=document.querySelector('#status');
      function show(which){tree.hidden=which!=='tree';panel.hidden=which!=='panel';run.hidden=which!=='run';ins.setAttribute('aria-pressed',String(which==='panel'))}
      document.querySelector('#artifact').onclick=()=>show('tree');ins.onclick=()=>show('panel');document.querySelector('#tool').onclick=()=>show('run');
      tree.querySelectorAll('[data-ui-node-key]').forEach(node=>node.onclick=()=>{selected=node.dataset.uiNodeKey;curve.hidden=selected!=='linear:target';pin.hidden=!selected.includes('copy:');quantity.hidden=!selected.includes('copy:');curve.value=curveValue;quantity.value=qty;pin.value=selected.includes('long-rail#0')?'100':selected.includes('short-rail#1')?'750':''});
      quantity.onblur=()=>qty=quantity.value;curve.onkeydown=e=>{if(e.key==='Enter'){curveValue=curve.value;if(${finish})status.textContent='Finalizing'}};
    </script>`);
  try { return await inspectCurveStructure(page, { startupTimeout: 500, startNest: async () => { await page.getByRole('button', {name:'Tool runs'}).click(); return 'framework.toolRun.7'; } }); }
  finally { await page.close(); }
}
try {
  const result = await synthetic(false);
  assert.equal(result.outcome, "passed");
  assert.equal(result.run, "framework.toolRun.7");
  assert.deepEqual(result.pins, { "long-rail#0": 100, "short-rail#1": 750 });
  await assert.rejects(() => synthetic(true), error => error instanceof CurveStructureInconclusive);
  console.log("Curve structural observation passed synthetic running and early completion checks; mounted behavior remains untested.");
} finally { await browser.close(); }
