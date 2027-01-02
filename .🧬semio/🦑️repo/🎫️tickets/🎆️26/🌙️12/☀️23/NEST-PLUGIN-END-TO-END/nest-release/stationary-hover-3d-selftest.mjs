import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectStationaryHover3d, stationaryPalletCandidates } from "./stationary-hover-3d.mjs";
const require = createRequire(resolve("package.json"));
const THREE = require("three");
const { chromium } = require("playwright");
const camera = { projection: "perspective", fov: 50, position: [3,3,3], target: [0,0,0], up: [0,0,1] };
const bar = { id: "bar", interactionId: "container:euro-pallet", meshId: "nest:unit", position: [1,0,0], scale: [.01,1,.01] };
assert.ok(stationaryPalletCandidates({ box: {x:0,y:0,width:600,height:400}, camera, instances: [bar] }, THREE).length);
assert.deepEqual(stationaryPalletCandidates({ box: null, camera, instances: [bar] }, THREE), []);
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 1000, height: 600 } });
  await page.setContent(`<!doctype html><style>.semio-world-3d-host{position:absolute;left:0;top:80px;width:600px;height:400px}canvas{width:600px;height:400px;background:#ddd} aside{position:absolute;left:700px;top:20px}</style>
    <aside><div role="treeitem" aria-label="Euro pallet 1200 x 800"><button>Euro pallet 1200 x 800</button></div><input data-ui-node-key="nest-nest3d-inspector.width.control" value="1200"></aside>
    <div class="semio-world-3d-host" data-world-geometry-revision="1"><div id="event-source" style="width:600px;height:400px"><canvas style="pointer-events:none" width="600" height="400"></canvas></div></div>`);
  await page.evaluate(({camera,bar}) => {
    const host = document.querySelector(".semio-world-3d-host"), canvas = host.querySelector("canvas"), input = document.querySelector("input");
    const set = (key, value) => host.setAttribute(key, JSON.stringify(value));
    set("data-viewport-camera-json", camera); set("data-instances-json", [bar]);
    set("data-selection-json", {}); set("data-guest-selection-json", {selectedIds:["container:euro-pallet"]});
    document.querySelector("#event-source").addEventListener("pointermove", () => { set("data-selection-json", {hoverTarget:{id:"container:euro-pallet"}}); set("data-guest-selection-json", {hoveredId:"container:euro-pallet"}); });
    input.addEventListener("change", () => { const restored = input.value === "1200"; host.setAttribute("data-world-geometry-revision", String(Number(host.getAttribute("data-world-geometry-revision")) + 1)); set("data-instances-json", [{...bar,position:restored ? bar.position : [1.5,0,0]}]); if (window.testMode === "move") document.querySelector("#event-source").dispatchEvent(new PointerEvent("pointermove", {bubbles:true,clientX:300,clientY:200})); if (window.testMode !== "stale") { set("data-selection-json", restored ? {hoverTarget:{id:"container:euro-pallet"}} : {}); set("data-guest-selection-json", restored ? {hoveredId:"container:euro-pallet"} : {}); } });
  }, {camera,bar});
  const result = await inspectStationaryHover3d(page, { startupTimeout: 2000 });
  assert.equal(result.outcome, "passed");
  assert.equal(result.pointerMoves, 0);
  assert.equal(result.before.guest.hoveredId, "container:euro-pallet");
  assert.equal(result.after.guest.hoveredId, undefined);
  assert.equal(result.restored.guest.hoveredId, "container:euro-pallet");
  for (const mode of ["stale", "move"]) {
    await page.evaluate(({bar,mode}) => {
      window.testMode = mode;
      const host = document.querySelector(".semio-world-3d-host");
      host.setAttribute("data-world-geometry-revision", "1");
      host.setAttribute("data-instances-json", JSON.stringify([bar]));
      host.setAttribute("data-selection-json", "{}");
      host.setAttribute("data-guest-selection-json", JSON.stringify({selectedIds:["container:euro-pallet"]}));
      document.querySelector("input").value = "1200";
    }, {bar,mode});
    await assert.rejects(inspectStationaryHover3d(page, {startupTimeout: 1000}));
  }
  console.log("Stationary 3D observer passed synthetic positive and negative checks; this is not product evidence.");
} finally { await browser.close(); }
