import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectLive2d, Live2dInconclusive } from "./live-2d-observation.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage();
  page.setDefaultTimeout(1000);
  await page.setContent(`<!doctype html>
    <button id="tool">Tool runs</button><button id="art">Artifact</button><button id="inspection">Inspection</button><button role="tab">Layout</button>
    <div data-slot="mode-dock-tab" data-window-id="nest2d-stock"><button role="tab">Stock</button></div>
    <div id="run" hidden><button data-ui-node-key="framework.toolRun.ready.toolRunStart" id="start">Start</button><span data-ui-node-key="framework.toolRun.ready.status">Ready</span><span data-ui-node-key="framework.toolRun.7.status" id="status" hidden>Running · Solving</span><span data-ui-node-key="framework.toolRun.7.progress-value">12</span></div>
    <div id="tree" hidden><div data-ui-node-key="copy:back#0"><span data-slot="tree-label" id="select">back#0</span></div></div>
    <table><tr><td id="stock">HDF board 8 mm</td><td id="dimensions">100 × 200</td></tr></table>
    <div id="panel" hidden><input data-ui-node-key="nest-nest2d-inspector.workLimit.control" value="1000"><input data-ui-node-key="nest-nest2d-inspector.width.control" id="width" value="100"><span data-ui-node-key="nest-nest2d-inspector.state" id="state">Waiting</span><button data-ui-node-key="nest-nest2d-inspector.pin" id="pin"><span>Pin</span></button><button data-ui-node-key="nest-nest2d-inspector.unpin" id="unpin"><span>Unpin</span></button></div>
    <script>
    const run=document.querySelector('#run'),tree=document.querySelector('#tree'),panel=document.querySelector('#panel'),status=document.querySelector('#status'),state=document.querySelector('#state');
    let savedLimit='1000'; function show(which){run.hidden=which!=='run';tree.hidden=which!=='tree';panel.hidden=which!=='panel';if(which==='panel'){const old=panel.querySelector('[data-ui-node-key=\"nest-nest2d-inspector.workLimit.control\"]'),next=old.cloneNode();next.value=savedLimit;old.replaceWith(next)}}
    panel.onkeydown=e=>{if(e.key!=='Enter'||e.target.dataset.uiNodeKey!=='nest-nest2d-inspector.workLimit.control')return;if('${mode}'!=='discard-live-limit'||status.hidden)savedLimit=e.target.value;if('${mode}'==='restart-live-limit'&&!status.hidden)status.dataset.uiNodeKey='framework.toolRun.8.status'}
    document.querySelector('#tool').onclick=()=>show('run');document.querySelector('#art').onclick=()=>show('tree');document.querySelector('#inspection').onclick=()=>show('panel');
    document.querySelector('#start').onclick=e=>{e.target.hidden=true;status.hidden=false;if('${mode}'==='complete')status.textContent='Complete, ready to finalize';if('${mode}'==='paused')status.textContent='Paused'};
    document.querySelector('#pin').onclick=()=>{state.textContent='Reserved [P]';if('${mode}'==='finish-after-pin')status.textContent='Complete, ready to finalize'};
    document.querySelector('#unpin').onclick=()=>state.textContent='Waiting';
    document.querySelector('#width').onkeydown=e=>{if(e.key==='Enter')document.querySelector('#dimensions').textContent=e.target.value+' × 200'};
    </script>`);
  try { return await inspectLive2d(page, { startupTimeout: 1000 }); } finally { await page.close(); }
}
try {
  const result = await synthetic("running");
  assert.equal(result.outcome, "passed"); assert.equal(result.runStatusKey, "framework.toolRun.7.status"); assert.equal(result.samples.length, 8); assert.equal(result.settings.runningWorkLimit, "1100000"); assert.equal(result.samples[0].progress, "12");
  for (const mode of ["complete", "finish-after-pin"]) await assert.rejects(() => synthetic(mode), e => e instanceof Live2dInconclusive);
  await assert.rejects(() => synthetic("paused"), /expected the same run to remain Running/);
  await assert.rejects(() => synthetic("discard-live-limit"), /running work limit must persist/);
  await assert.rejects(() => synthetic("restart-live-limit"));
  console.log("2D live probe exercised pin, unpin and stock edit with completion classified inconclusive.");
} finally { await browser.close(); }
