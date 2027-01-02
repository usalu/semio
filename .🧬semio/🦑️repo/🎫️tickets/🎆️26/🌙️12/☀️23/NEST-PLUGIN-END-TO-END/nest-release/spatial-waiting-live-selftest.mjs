import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectSpatialWaiting, SpatialWaitingInconclusive } from "./spatial-waiting-live.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
  page.setDefaultTimeout(1000);
  await page.setContent(`<!doctype html><button>Inspection</button><button>Tool runs</button><button role="tab">Layout</button>
    <button data-ui-node-key="nest-nest3d-inspector.objective.control">Objective</button>
    <button role="option">Subset sum (volume)</button>
    <input data-ui-node-key="nest-nest3d-inspector.targetVolume.control"><input data-ui-node-key="nest-nest3d-inspector.workLimit.control">
    <div data-ui-node-key="framework.toolRun.7.status" id="status">Running · Compressing</div>
    <div data-ui-node-key="nest-nest3d-inspector.state" id="state">waiting for a place</div>
    <div data-ui-node-key="nest-nest3d-inspector.pin"><button id="pin">Pin</button></div><div data-ui-node-key="nest-nest3d-inspector.unpin"><button id="unpin">Unpin</button></div>
    <div class="semio-world-3d-host" style="width:600px;height:300px" data-instances-json='[{"id":"copy:carton#7","interactionId":"copy:carton#7","meshId":"part:carton","position":[0,-0.2,0]}]' data-selection-json='{}' data-guest-selection-json='{}'><canvas width="600" height="300" style="width:100%;height:100%"></canvas></div>
    <script>
      const host=document.querySelector('.semio-world-3d-host'), status=document.querySelector('#status'), state=document.querySelector('#state');
      let moves=0, clicks=0;
      host.onmousemove=()=>{moves++;host.dataset.gumballHandleHit=("${mode}"==='occluded' && moves===1)?'moveX':'';host.dataset.selectionJson=JSON.stringify({hoverTarget:{id:'copy:carton#7'}})};
      host.onclick=()=>{clicks++;if("${mode}"==='moving' && clicks===1){host.dataset.instancesJson=JSON.stringify([{id:'copy:carton#7',interactionId:'copy:carton#7',meshId:'part:carton',position:[0,-0.3,0]}]);return;}host.dataset.selectionJson=JSON.stringify({hoverTarget:{id:'copy:carton#7'},selectedIds:['copy:carton#7']});host.dataset.guestSelectionJson=JSON.stringify({selectedIds:["${mode}"==='wrong-selection'?'copy:other#1':'copy:carton#7']})};
      document.querySelector('#pin').onclick=()=>{state.textContent='waiting · pinned';if("${mode}"==='finish')status.textContent='Complete, ready to finalize'};
      document.querySelector('#unpin').onclick=()=>state.textContent='waiting for a place';
      if("${mode}"==='paused')status.textContent='Paused';
    </script>`);
  try { return await inspectSpatialWaiting(page, { startNest: async () => 'framework.toolRun.7', startupTimeout: 1000 }); }
  finally { await page.close(); }
}
try {
  const result = await synthetic('running');
  assert.equal(result.outcome, 'passed'); assert.equal(result.copy, 'copy:carton#7');
  assert.deepEqual(result.samples.map(x => x.phase), ['before physical hover','after selecting waiting geometry','after reserve','after release']);
  await assert.rejects(() => synthetic('finish'), e => e instanceof SpatialWaitingInconclusive && /finished/.test(e.message));
  await assert.rejects(() => synthetic('paused'), /same run must be Running/);
  await assert.rejects(() => synthetic('wrong-selection'), /failed to select persistently hovered staging geometry/);
  for (const mode of ['moving','occluded']) { const recovered = await synthetic(mode); assert.equal(recovered.outcome, 'passed'); assert.ok(recovered.probes.some(p => p.skipped)); }
  console.log('Synthetic waiting-copy selection and reserve/release passed; early completion, pause and wrong selection were rejected.');
} finally { await browser.close(); }
