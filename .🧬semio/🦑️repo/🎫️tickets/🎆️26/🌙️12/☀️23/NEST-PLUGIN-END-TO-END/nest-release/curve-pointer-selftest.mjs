import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectCurvePointer, vertexGripScreen, CurvePointerInconclusive } from "./curve-pointer-observation.mjs";
const grip = vertexGripScreen({x:0,y:0,width:900,height:600}, [[0,0],[600,0],[600,400],[1000,400]]);
assert.ok(Math.abs(grip.scale - 520 / 1220) < 1e-12);
assert.ok(Math.abs(grip.x - (450 - 470 * grip.scale)) < 1e-9);
assert.ok(Math.abs(grip.y - (300 - 150 * grip.scale - 18)) < 1e-9);
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(hit) {
  const page = await browser.newPage({ viewport: { width: 1200, height: 900 } });
  page.setDefaultTimeout(1000);
  await page.setContent(`<!doctype html>
    <button role="tab">Layout</button><button>Artifact</button><button>Inspection</button>
    <input aria-label="Target points: x,y; x,y" data-ui-node-key="nest-nest2d-inspector.linearCurve.control" value="0,0;600,0;600,400;1000,400">
    <div data-ui-node-key="nest-nest2d-inspector.linear-target-edit" id="help" hidden>Target curve</div>
    <div data-drawing-surface id="surface" style="position:absolute;left:40px;top:150px;width:900px;height:600px"><canvas style="width:100%;height:100%"></canvas></div>
    <script>
      const surface=document.querySelector("#surface"),help=document.querySelector("#help"),field=document.querySelector("input");let selected=false,start=null;
      surface.onpointerdown=e=>{const box=surface.getBoundingClientRect(),scale=520/1220,x=box.left+box.width/2-470*scale,y=box.top+box.height/2-150*scale-18;if(${hit} && Math.hypot(e.clientX-x,e.clientY-y)<5) start=[e.clientX,e.clientY]};
      surface.onpointerup=e=>{if(!start)return;if(!selected){selected=true;help.hidden=false}else {const dx=(e.clientX-start[0])/(520/1220);field.value=dx+",0;600,0;600,400;1000,400"}start=null};
    </script>`);
  try { return await inspectCurvePointer(page, { startupTimeout: 500 }); } finally { await page.close(); }
}
try {
  const result = await synthetic(true);
  assert.equal(result.outcome, "passed"); assert.equal(result.selectedByPointer, true); assert.deepEqual(result.restored, result.initial);
  await assert.rejects(() => synthetic(false), (error) => error instanceof CurvePointerInconclusive && /did not select/.test(error.message));
  console.log("Synthetic Playwright pointer selection, vertex drag and restore pass; a missed grip is inconclusive.");
} finally { await browser.close(); }
