import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectTarget2d, Target2dInconclusive } from "./target-2d-live.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage({ viewport:{width:1000,height:800} });
  await page.setContent(`<!doctype html><button>Inspection</button><button>Tool runs</button><button>Artifact</button><button role="tab">Layout</button><button role="tab">Stock</button>
    <input data-ui-node-key="nest-nest2d-inspector.label.control" id="label" value="HDF board 8 mm" style="display:none"><input data-ui-node-key="nest-nest2d-inspector.workLimit.control"><input data-ui-node-key="nest-nest2d-inspector.width.control" id="width" value="2440">
    <span data-ui-node-key="framework.toolRun.7.status" id="status">Running · Constructing</span>
    <div data-ui-node-key="stock:back-board" aria-selected="false" id="stock">HDF board 8 mm</div>
    <div data-drawing-surface style="width:800px;height:520px"><canvas width="800" height="520" style="width:100%;height:100%"></canvas></div>
    <table><tr><td>HDF board 8 mm</td><td id="size">2440 × 1220</td></tr></table>
    <script>
    const stock=document.querySelector('#stock'), width=document.querySelector('#width'),status=document.querySelector('#status');
    const canvas = document.querySelector('canvas'), context = canvas.getContext('2d');
    const heading = (x, y) => {
      context.strokeStyle = '#246bff'; context.beginPath(); context.moveTo(x, y - 4);
      context.lineTo(x + 4, y); context.lineTo(x, y + 4); context.lineTo(x - 4, y);
      context.closePath(); context.stroke();
    };
    if ("${mode}" !== 'missing-marker') heading(140, 180);
    if ("${mode}" === 'ambiguous-marker') heading(140, 210);
    window.sheetClicks = 0;
    canvas.onclick = event => {
      window.sheetClicks++;
      if (Math.hypot(event.offsetX - 140, event.offsetY - 180) > 2) return;
      setTimeout(() => {
        if ("${mode}" === 'inspector-only') document.querySelector('#label').style.display = 'block';
        else if ("${mode}" !== 'no-select') stock.setAttribute('aria-selected', 'true');
      }, 180);
    };
    width.onblur=()=>{document.querySelector('#size').textContent=width.value+' × 1220';if(width.value==='2450'&&"${mode}"==='finish')status.textContent='Complete';if(width.value==='2450'&&"${mode}"==='lost')stock.setAttribute('aria-selected','false')};
    if("${mode}"==='paused')status.textContent='Paused';
    </script>`);
  try {
    const result = await inspectTarget2d(page,{startNest:async()=> 'framework.toolRun.7',startupTimeout:1000});
    assert.equal(await page.evaluate(() => window.sheetClicks), 1);
    return result;
  } finally {await page.close()}
}
try {
 const result=await synthetic('running');assert.equal(result.outcome,'passed');assert.deepEqual(result.width,{before:2440,changed:2450,restored:2440});
 const alternate=await synthetic('inspector-only');assert.equal(alternate.selectionWitness,'inspector');
 await assert.rejects(()=>synthetic('finish'), e=>e instanceof Target2dInconclusive && /finished/.test(e.message));
 await assert.rejects(()=>synthetic('paused'), /same run must be Running/);
 await assert.rejects(()=>synthetic('lost'), /Expected values to be strictly equal/);
 await assert.rejects(()=>synthetic('no-select'), e=>e instanceof Target2dInconclusive && /did not select/.test(e.message));
 for (const mode of ['missing-marker', 'ambiguous-marker']) {
   await assert.rejects(() => synthetic(mode), e => e instanceof Target2dInconclusive && /No unique painted/.test(e.message));
 }
 console.log('Synthetic physical sheet selection and resize passed; completion, pause, lost selection and missed hit rejected.');
} finally {await browser.close()}
