import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectTarget3d, Target3dInconclusive } from "./target-3d-live.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode) {
  const page = await browser.newPage();
  await page.setContent(`<!doctype html><button>Inspection</button><button>Tool runs</button>
    <div data-ui-node-key="framework.toolRun.7.status" id="status">Running · Constructing</div>
    <div class="semio-world-3d-host" style="width:20px;height:20px" data-guest-selection-json='{"selectedIds":["container:euro-pallet"]}'></div>
    <input data-ui-node-key="nest-nest3d-inspector.width.control" value="1200" id="width"><table><tr><td>Euro pallet 1200 x 800</td><td id="size">1200 × 800 × 1500</td></tr></table>
    <script>
      const width=document.querySelector('#width'), status=document.querySelector('#status'), host=document.querySelector('.semio-world-3d-host');
      width.onblur=()=>{if("${mode}"!=='no-commit')document.querySelector('#size').textContent=width.value+' × 800 × 1500';if(width.value==='1300'&&"${mode}"==='finish')status.textContent='Complete, ready to finalize';if(width.value==='1300'&&"${mode}"==='lost')host.dataset.guestSelectionJson=JSON.stringify({selectedIds:[]})};
      if("${mode}"==='paused')status.textContent='Paused';
    </script>`);
  try { return await inspectTarget3d(page, { startupTimeout:1000, hover:async()=>({run:'framework.toolRun.7',cage:{outcome:mode==='no-cage'?'inconclusive':'passed',hover:{id:'container:euro-pallet'}}}) }); }
  finally { await page.close(); }
}
try {
  const result=await synthetic('running');assert.equal(result.outcome,'passed');assert.deepEqual(result.width,{before:1200,changed:1300,restored:1200});
  await assert.rejects(()=>synthetic('finish'), e=>e instanceof Target3dInconclusive && /finished/.test(e.message));
  await assert.rejects(()=>synthetic('no-cage'), e=>e instanceof Target3dInconclusive && /cage/.test(e.message));
  await assert.rejects(()=>synthetic('paused'), /same run must be Running/);
  await assert.rejects(()=>synthetic('lost'), /Target identity lost/);
  await assert.rejects(()=>synthetic('no-commit'), /Timeout/);
  console.log('Synthetic target resize and restore passed; early completion, pause, missing cage, selection loss and absent commit rejected.');
} finally { await browser.close(); }
