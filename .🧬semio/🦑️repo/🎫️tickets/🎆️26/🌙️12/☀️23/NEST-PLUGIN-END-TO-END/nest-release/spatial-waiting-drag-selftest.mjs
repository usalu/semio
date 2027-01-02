import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectSpatialWaitingDrag } from "./spatial-waiting-drag.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
  await page.setContent(`<!doctype html><button>Inspection</button><div data-ui-node-key="nest-nest3d-inspector.state">waiting for a place</div>
    <div class="semio-world-3d-host" style="width:600px;height:300px" data-instances-json='[{"id":"copy:carton#7","interactionId":"copy:carton#7","meshId":"part:carton","position":[0,-1,0]}]' data-guest-selection-json='{"selectedIds":["copy:carton#7"]}' data-gumball-hits='[{"kind":"origin","sx":100,"sy":100},{"kind":"moveX","sx":150,"sy":100,"ndcZ":0}]'><canvas width="600" height="300" style="width:100%;height:100%"></canvas></div>
    <script>
      const host=document.querySelector('.semio-world-3d-host');let held=false;
      function body(x){host.dataset.instancesJson=JSON.stringify([{id:'copy:carton#7',interactionId:'copy:carton#7',meshId:'part:carton',position:[x,-1,0]}])}
      host.onmousemove=e=>{const r=host.getBoundingClientRect();const x=e.clientX-r.x,y=e.clientY-r.y;host.dataset.gumballHandleHit=(x>95&&x<155&&Math.abs(y-100)<10)?'moveX':'';if(held&&"${mode}"!=='no-move')body(0.15)};
      host.onmousedown=()=>{held=true;host.dataset.gumballDragHandle="${mode}"==='wrong-handle'?'moveY':'moveX'};
      host.onmouseup=()=>{held=false;host.dataset.gumballDragHandle='';body(0)};
    </script>`);
  const samples=[];
  try { return await inspectSpatialWaitingDrag(page, { id:'copy:carton#7', timeout: 300, running: async phase=>{samples.push(phase);if(mode==='finish' && phase==='during waiting drag')throw Error('run finished during drag')}, stop:(message,evidence)=>{throw Object.assign(Error(message),{evidence})} }); }
  finally { await page.close(); }
}
try {
  const result=await synthetic('running');assert.equal(result.outcome,'passed');assert.notDeepEqual(result.held.position,result.before.position);assert.deepEqual(result.after.position,result.before.position);
  await assert.rejects(()=>synthetic('no-move'),/did not visibly move/);
  await assert.rejects(()=>synthetic('wrong-handle'),/did not begin/);
  await assert.rejects(()=>synthetic('finish'),/run finished during drag/);
  console.log('Synthetic physical waiting drag passed; stationary, wrong-handle and completed-run cases rejected.');
} finally { await browser.close(); }
