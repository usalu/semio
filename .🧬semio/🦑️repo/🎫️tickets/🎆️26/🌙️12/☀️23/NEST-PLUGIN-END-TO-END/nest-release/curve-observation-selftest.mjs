import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectCurve, parseCurve } from "./curve-observation.mjs";

assert.deepEqual(parseCurve("0,0; 1, 2"), [[0, 0], [1, 2]]);
assert.throws(() => parseCurve("0,; 1,2"));
assert.throws(() => parseCurve("0,0; nope,2"));
const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
try {
  const page = await browser.newPage();
  await page.setContent(`<!doctype html>
    <button id="artifact">Artifact</button><button id="inspection">Inspection</button>
    <div id="tree"><div data-ui-node-key="linear:target"><span data-slot="tree-label">Target curve</span></div>
      <div data-ui-node-key="linear:copy:long-rail#0">long-rail#0</div><div data-ui-node-key="linear:copy:long-rail#1">long-rail#1</div>
      <div data-ui-node-key="linear:copy:short-rail#0">short-rail#0</div><div data-ui-node-key="linear:copy:short-rail#1">short-rail#1</div><div data-ui-node-key="linear:copy:short-rail#2">short-rail#2</div></div>
    <div id="panel" hidden><input aria-label="Target points: x,y; x,y" data-ui-node-key="nest-nest2d-inspector.linearCurve.control" value="0,0;600,0;600,400;1000,400">
      <div data-ui-node-key="nest-nest2d-inspector.linear-target-edit">Drag the cross to move the curve, drag a point handle to adjust it, or use the arrow keys to nudge the target.</div></div>
    <button role="tab" id="layout">Layout</button><canvas width="100" height="100"></canvas>
    <script>
      const tree = document.querySelector("#tree"), panel = document.querySelector("#panel"), field = document.querySelector("input");
      document.querySelector("#artifact").onclick = () => {tree.hidden=false;panel.hidden=true};
      document.querySelector("#inspection").onclick = () => {tree.hidden=true;panel.hidden=false};
      document.querySelector("#layout").onkeydown = event => {const d=event.key==="ArrowRight"?1:event.key==="ArrowLeft"?-1:0;field.value=field.value.split(";").map(p=>{const [x,y]=p.split(",").map(Number);return [x+d,y].join(",")}).join(";")};
    </script>`);
  const result = await inspectCurve(page, { startupTimeout: 2000 });
  assert.deepEqual(result.restored, result.initial);
  console.log("Curve diagnostic exercised against a synthetic Playwright page; application behavior remains untested.");
} finally { await browser.close(); }
