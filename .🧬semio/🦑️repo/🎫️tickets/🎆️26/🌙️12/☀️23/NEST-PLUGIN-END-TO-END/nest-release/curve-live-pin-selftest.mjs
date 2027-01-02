import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectCurveLivePin, CurveLivePinInconclusive } from "./curve-live-pin-observation.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage();
  page.setDefaultTimeout(400);
  await page.setContent(`<!doctype html>
    <button role="tab">Layout</button><button id="artifact">Artifact</button><button id="inspection">Inspection</button><button id="runs">Tool runs</button>
    <div id="tree" hidden><div data-ui-node-key="linear:copy:long-rail#0"><span data-slot="tree-label">long-rail#0</span></div><div data-ui-node-key="linear:copy:short-rail#0"><span data-slot="tree-label">short-rail#0</span></div></div>
    <div id="panel" hidden><input data-ui-node-key="nest-nest2d-inspector.linear-distance.control" value="100"><input data-ui-node-key="nest-nest2d-inspector.linear-group-Quantity.control" value="3"><span data-ui-node-key="nest-nest2d-inspector.linear-state">100.0 mm</span><button data-ui-node-key="nest-nest2d-inspector.pin">Pin at displayed position</button><button data-ui-node-key="nest-nest2d-inspector.unpin">Unpin</button></div>
    <div id="run" hidden><span data-ui-node-key="framework.toolRun.7.status">Running</span></div>
    <div data-drawing-surface data-canvas-hover-geometry="${"a".repeat(64)}"><canvas></canvas></div>
    <script>
      const tree=document.querySelector('#tree'),panel=document.querySelector('#panel'),run=document.querySelector('#run'),status=run.firstElementChild,input=panel.querySelector('input'),quantity=panel.querySelectorAll('input')[1],state=panel.querySelector('span'),surface=document.querySelector('[data-drawing-surface]');let revision=0,selected='long';
      function show(which){tree.hidden=which!=='tree';panel.hidden=which!=='panel';run.hidden=which!=='run'}
      document.querySelector('#artifact').onclick=()=>show('tree');document.querySelector('#inspection').onclick=()=>show('panel');document.querySelector('#runs').onclick=()=>show('run');
      tree.querySelectorAll('[data-ui-node-key]').forEach(node=>node.onclick=()=>{selected=node.dataset.uiNodeKey.includes('short-rail')?'short':'long';input.hidden=selected!=='long';quantity.hidden=selected!=='short'});
      panel.querySelectorAll('button').forEach(button=>button.onclick=()=>{input.value=button.textContent==='Unpin'?'':'125';state.textContent='125.0 mm';if('${mode}'!=='stale')surface.dataset.canvasHoverGeometry=(++revision).toString(16).padStart(64,'0');if('${mode}'==='complete')status.textContent='Finalizing';if('${mode}'==='paused')status.textContent='Paused'});
    </script>`);
  try { return await inspectCurveLivePin(page, { startupTimeout: 400, startNest: async () => { await page.getByRole("button", { name: "Tool runs" }).click(); return "framework.toolRun.7"; } }); }
  finally { await page.close(); }
}
try {
  const result = await synthetic("running");
  assert.deepEqual(result.transitions.map(row => row.action), ["unpin", "pin", "unpin", "pin"]);
  assert.deepEqual(result.transitions.map(row => row.value), ["", "125", "", "125"]);
  assert.equal(result.samples.length, 8);
  await assert.rejects(() => synthetic("complete"), error => error instanceof CurveLivePinInconclusive);
  await assert.rejects(() => synthetic("paused"), /same run must be Running/);
  await assert.rejects(() => synthetic("stale"));
  console.log("Curve live pin synthetic checks passed, including completion, pause and stale projection rejection.");
} finally { await browser.close(); }
