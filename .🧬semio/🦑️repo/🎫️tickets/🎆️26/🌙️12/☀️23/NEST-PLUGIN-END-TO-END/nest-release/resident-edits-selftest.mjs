import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectResidentEdits } from "./resident-edits-observation.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
try {
  const page = await browser.newPage();
  await page.setContent(`<!doctype html>
    <button id="tools">Tool runs</button><button id="inspection">Inspection</button>
    <span data-ui-node-key="framework.toolRun.7.status" id="status">Running · Compressing</span>
    <div data-slot="mode-dock-tab" data-window-id="nest3d-containers"><button role="tab">Containers</button></div>
    <div data-slot="mode-dock-tab" data-window-id="nest3d-parts"><button role="tab">Parts</button></div>
    <table><tr><td id="stock-label">Euro pallet 1200 x 800</td><td id="size">1200 × 800</td></tr>
    <tr><td id="part-label">Glassware carton</td><td id="count">3</td></tr></table>
    <div id="panel" hidden><input type="number" id="width" data-ui-node-key="nest-nest3d-inspector.width.control" value="1200">
    <input type="number" id="quantity" data-ui-node-key="nest-nest3d-inspector.quantity.control" value="3" hidden></div>
    <script>
      let selected="stock"; const status=document.querySelector("#status"),panel=document.querySelector("#panel"),width=document.querySelector("#width"),quantity=document.querySelector("#quantity");
      document.querySelector("#tools").onclick=()=>{status.hidden=false;panel.hidden=true};
      document.querySelector("#inspection").onclick=()=>{status.hidden=true;panel.hidden=false;width.hidden=selected!=="stock";quantity.hidden=selected!=="part"};
      document.querySelector("#stock-label").onclick=()=>{selected="stock";width.hidden=false;quantity.hidden=true};
      document.querySelector("#part-label").onclick=()=>{selected="part";width.hidden=true;quantity.hidden=false};
      width.onkeydown=e=>{if(e.key==="Enter")document.querySelector("#size").textContent=width.value+" × 800"};
      quantity.onkeydown=e=>{if(e.key==="Enter")document.querySelector("#count").textContent=quantity.value};
    </script>`);
  const startNest = async () => "framework.toolRun.7";
  const result = await inspectResidentEdits(page, { startNest });
  assert.equal(result.samples.length, 5);
  assert.equal(result.originalWidth, 1200);
  assert.equal(result.originalQuantity, 3);
  await page.locator("#status").evaluate((node) => { node.textContent = "Paused"; });
  await assert.rejects(() => inspectResidentEdits(page, { startNest }), /must still report Running/);
  await page.locator("#status").evaluate((node) => { node.textContent = "Complete, ready to finalize"; });
  await assert.rejects(() => inspectResidentEdits(page, { startNest }), /must still report Running/);
  console.log("Synthetic Playwright resident diagnostic passes Running and rejects Paused and Complete; product remains untested.");
} finally { await browser.close(); }
