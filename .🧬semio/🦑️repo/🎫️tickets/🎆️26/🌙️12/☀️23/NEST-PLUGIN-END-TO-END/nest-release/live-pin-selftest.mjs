import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectLivePin, LivePinInconclusive } from "./live-pin-observation.mjs";
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
async function synthetic(mode, configured) {
  const page = await browser.newPage();
  page.setDefaultTimeout(1000);
  await page.setContent(`<!doctype html>
    <button id="tool">Tool runs</button><button id="art">Artifact</button><button id="inspection">Inspection</button><button role="tab">Layout</button>
    <div id="run-panel" hidden><button data-ui-node-key="framework.toolRun.ready.toolRunStart" id="start">Start</button><span data-ui-node-key="framework.toolRun.ready.status">Ready</span><span data-ui-node-key="framework.toolRun.7.status" id="status" hidden>Running · Compressing</span></div>
    <div id="tree" hidden><div role="treeitem" aria-label="carton-large#0"><span data-slot="tree-label" id="select">carton-large#0</span></div></div>
    <div id="panel" hidden><div id="rules"><input data-ui-node-key="nest-nest3d-inspector.stallRounds.control"><input data-ui-node-key="nest-nest3d-inspector.workLimit.control"></div>
    <div id="copy" hidden><span data-ui-node-key="nest-nest3d-inspector.state" id="state">pinned [P]</span>
      <button data-ui-node-key="nest-nest3d-inspector.unpin" id="unpin"><span>Unpin</span></button><button data-ui-node-key="nest-nest3d-inspector.pin" id="pin"><span>Pin</span></button></div></div>
    <script>
      let selected=false;const run=document.querySelector("#run-panel"),tree=document.querySelector("#tree"),panel=document.querySelector("#panel"),status=document.querySelector("#status"),state=document.querySelector("#state");
      function show(which){run.hidden=which!=="run";tree.hidden=which!=="tree";panel.hidden=which!=="panel";document.querySelector("#rules").hidden=selected;document.querySelector("#copy").hidden=!selected}
      document.querySelector("#tool").onclick=()=>show("run");document.querySelector("#art").onclick=()=>show("tree");document.querySelector("#inspection").onclick=()=>show("panel");
      document.querySelector("#select").onclick=()=>{selected=true};
      document.querySelector("#start").onclick=e=>{e.target.hidden=true;status.hidden=false;if("${mode}"==="complete")status.textContent="Complete, ready to finalize";if("${mode}"==="paused")status.textContent="Paused"};
      document.querySelector("#unpin").onclick=()=>{state.textContent="free";if("${mode}"==="finish-after-unpin")status.textContent="Complete, ready to finalize"};
      document.querySelector("#pin").onclick=()=>{state.textContent="pinned [P]"};
    </script>`);
  try { return await inspectLivePin(page, { configured, startupTimeout: 1000 }); } finally { await page.close(); }
}
try {
  for (const configured of [false, true]) {
    const result = await synthetic("running", configured);
    assert.equal(result.outcome, "passed"); assert.equal(result.runStatusKey, "framework.toolRun.7.status"); assert.equal(result.samples.length, 3);
    if (configured) assert.deepEqual(result.settings, { stallRounds: "10000", workLimit: "1000000" });
  }
  for (const mode of ["complete", "finish-after-unpin"]) await assert.rejects(() => synthetic(mode, false), (error) => error instanceof LivePinInconclusive && /finished/.test(error.message));
  await assert.rejects(() => synthetic("paused", false), /expected the same run to remain Running/);
  console.log("Synthetic Playwright live pin passed default and configured paths; completion is inconclusive and pause is refused.");
} finally { await browser.close(); }
