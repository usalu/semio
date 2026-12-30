import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectSubsetSum } from "./subset-sum-observation.mjs";
import { startNest } from "./mount-observation.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
const html = broken => `<!doctype html><button onclick="panel('inspector')">Inspection</button><button onclick="panel('tools')">Tool runs</button>
<section id="inspector"><select aria-label="Solver objective" data-ui-node-key="nest-nest3d-inspector.objective.control" onchange="choose(this.value)"><option value="minimiseExtent">Lowest height</option><option value="subsetSum">Subset sum (volume)</option></select><input aria-label="Subset-sum target (mm³)" data-ui-node-key="nest-nest3d-inspector.targetVolume.control" onblur="commit(this.value)"></section>
<section id="tools" hidden><div data-ui-node-key="framework.toolRun.ready" aria-label="Nest"><button data-ui-node-key="framework.toolRun.ready.toolRunStart" onclick="start()">Start</button></div><div id="status"></div></section>
<div data-slot="mode-dock-tab" data-window-id="nest3d-report"><button role="tab" onclick="showReport()">Report</button></div><table id="report"></table>
<script>let objective='minimiseExtent',target='',running=false;function panel(id){document.getElementById('inspector').hidden=id!=='inspector';document.getElementById('tools').hidden=id!=='tools';document.querySelector('[data-ui-node-key$="objective.control"]').value=objective;document.querySelector('[data-ui-node-key$="targetVolume.control"]').value=target;}function choose(value){objective=value;if(value==='subsetSum'&&!target&&!${broken})target='96000000';document.querySelector('[data-ui-node-key$="targetVolume.control"]').value=target;}function commit(value){target=value}function start(){running=true;document.getElementById('status').innerHTML='<div data-ui-node-key="framework.toolRun.7.status">Running</div>'}function showReport(){if(running&&objective==='subsetSum')document.getElementById('report').innerHTML='<tbody><tr><td>Best packed volume / target</td><td>0.00 / '+Number(target).toFixed(2)+' mm³</td></tr></tbody>'}</script>`;
try {
  for (const broken of [false,true]) {
    const page = await browser.newPage(); page.setDefaultTimeout(1000); await page.setContent(html(broken));
    if (broken) await assert.rejects(() => inspectSubsetSum(page,{startNest,startupTimeout:500}));
    else { const result=await inspectSubsetSum(page,{startNest,startupTimeout:2000}); assert.deepEqual(result,{automaticTarget:96000000,explicitTarget:1234567.25,runStatusKey:"framework.toolRun.7.status",report:"Best packed volume / target 0.00 / 1234567.25 mm³"}); }
    await page.close();
  }
  console.log("PASS: synthetic subset inspector, remount, resident report and missing-default rejection");
} finally { await browser.close(); }
