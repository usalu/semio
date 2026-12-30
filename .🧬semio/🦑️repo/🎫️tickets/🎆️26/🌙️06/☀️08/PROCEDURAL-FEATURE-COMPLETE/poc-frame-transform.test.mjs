import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { installFrameTransformWitness, sampleWitnessedRectangleEdges, decideWitnessedRectangle, planWitnessedFrame, createWitnessCapture } from "./poc-frame-transform.mjs";
const require = createRequire(import.meta.url);
const { createCanvas } = require("@napi-rs/canvas");
const { mat2d } = require("gl-matrix");
const cases = JSON.parse(await readFile(new URL("./poc-frame-transform-fixture.json", import.meta.url)));
const decisions = JSON.parse(await readFile(new URL("./poc-outline-comparison.fixture.json", import.meta.url)));
test("same-frame stroke calibration decisions", () => {
  for (const row of decisions) assert.equal(decideWitnessedRectangle(row.expected, row.stale), row.accept, row.name);
});
const normalization = JSON.parse(await readFile(new URL("./poc-outline-normalization.fixture.json", import.meta.url)));
test("late fit and all acceptance stages normalize only a current witnessed frame", () => {
  for (const row of normalization) assert.equal(planWitnessedFrame(row.pair, row.attempts), row.expected, row.name);
});
test("late refit in each phase reopens bounded normalization", () => {
  const casesByName = new Map(normalization.map((row) => [row.name, row.pair]));
  const drive = (names) => {
    let zooms = 0; const actions = [];
    for (const name of names) {
      const action = planWitnessedFrame(casesByName.get(name), zooms);
      actions.push(action); if (action === "zoom") zooms++;
      if (action === "accept" || action === "refuse") break;
    }
    return { actions, zooms };
  };
  for (const phase of ["initial offscreen fits", "edited offscreen", "retention offscreen"]) {
    assert.deepEqual(drive(["missing witness waits", phase, "late fit requires another zoom", "stale outline waits", "painted outline succeeds"]), { actions: ["wait", "zoom", "zoom", "wait", "accept"], zooms: 2 });
  }
  assert.equal(drive(Array(9).fill("initial offscreen fits")).actions.at(-1), "refuse");
});
test("acceptance retains the exact accepted frame without a later sample", () => {
  const capture = createWitnessCapture();
  assert.throws(() => capture.take());
  const source = structuredClone(normalization.find((row) => row.name === "painted outline succeeds").pair);
  const expected = structuredClone(source);
  assert.equal(capture.offer(source, 0), "accept");
  source.stale = null; source.frame.matrix[0] = 123;
  assert.deepEqual(capture.take(), expected);
});
test("real canvas frame transform and exact projected edges", () => {
  const first = createCanvas(1, 1).getContext("2d");
  globalThis.window = {};
  globalThis.CanvasRenderingContext2D = first.constructor;
  globalThis.HTMLCanvasElement = createCanvas(1,1).constructor;
  installFrameTransformWitness();
  const drawing = createCanvas(100, 100), overlay = createCanvas(100, 100);
  const surface = { querySelector: () => drawing };
  overlay.closest = () => surface;
  const hud = overlay.getContext("2d");
  hud.setTransform(1,0,0,1,0,0); hud.clearRect(0,0,100,100); hud.setTransform(1,0,0,1,0,0); hud.translate(50,50); hud.scale(3,3);
  assert.equal(window.__semioFrameTransformV1.get(overlay), undefined, "overlay cannot issue a drawing witness");
  drawing.closest = () => surface;
  const unsupported = drawing.getContext("2d");
  unsupported.setTransform(2,0,0,2,50,50);
  assert.equal(window.__semioFrameTransformV1.get(drawing), undefined, "unknown frame sequence refuses");
  for (const { name, width, height, dpr, camera } of cases) {
    const canvas = createCanvas(width * dpr, height * dpr);
    canvas.closest = () => ({ querySelector: () => canvas });
    Object.defineProperties(canvas, { clientWidth: { value: width }, clientHeight: { value: height } });
    globalThis.document = { querySelectorAll: () => [canvas] };
    const ctx = canvas.getContext("2d");
    ctx.setTransform(1,0,0,1,0,0); ctx.clearRect(0,0,canvas.width,canvas.height);
    ctx.fillStyle = "white"; ctx.fillRect(0,0,canvas.width,canvas.height);
    ctx.save(); ctx.setTransform(dpr,0,0,dpr,0,0);
    ctx.translate(width/2-camera.x*camera.zoom,height/2-camera.y*camera.zoom); ctx.scale(camera.zoom,camera.zoom);
    const expected = mat2d.create(); mat2d.scale(expected,expected,[dpr,dpr]); mat2d.translate(expected,expected,[width/2-camera.x*camera.zoom,height/2-camera.y*camera.zoom]); mat2d.scale(expected,expected,[camera.zoom,camera.zoom]);
    const found = window.__semioFrameTransformV1.get(canvas);
    assert.deepEqual(found.matrix, Array.from(expected), name);
    ctx.strokeStyle = "black"; ctx.lineWidth = 1 / camera.zoom; ctx.strokeRect(0,0,30,10); ctx.restore();
    assert(sampleWitnessedRectangleEdges("canvas",30,10)?.every(value => value >= 4), name);
    assert(sampleWitnessedRectangleEdges("canvas",34,10)?.[3] < 4, name + " wrong width");
    ctx.setTransform(1,0,0,1,0,0); ctx.clearRect(0,0,canvas.width,canvas.height);
    ctx.fillStyle = "white"; ctx.fillRect(0,0,canvas.width,canvas.height);
    ctx.save(); ctx.setTransform(dpr,0,0,dpr,0,0);
    ctx.translate(width/2-camera.x*camera.zoom,height/2-camera.y*camera.zoom); ctx.scale(camera.zoom,camera.zoom);
    ctx.strokeStyle = "black"; ctx.lineWidth = 1 / camera.zoom; ctx.strokeRect(0,0,34,10); ctx.restore();
    assert(sampleWitnessedRectangleEdges("canvas",34,10)?.every(value => value >= 4), name + " edited");
    assert(sampleWitnessedRectangleEdges("canvas",30,10)?.[3] < 4, name + " previous edge absent");
    const paintWithGrid = (stale) => {
      ctx.setTransform(1,0,0,1,0,0); ctx.clearRect(0,0,canvas.width,canvas.height);
      ctx.fillStyle = "white"; ctx.fillRect(0,0,canvas.width,canvas.height);
      ctx.save(); ctx.setTransform(dpr,0,0,dpr,0,0);
      ctx.translate(width/2-camera.x*camera.zoom,height/2-camera.y*camera.zoom); ctx.scale(camera.zoom,camera.zoom);
      ctx.lineWidth = 1 / camera.zoom; ctx.strokeStyle = "rgb(230,230,230)"; ctx.beginPath(); ctx.moveTo(30,-5); ctx.lineTo(30,15); ctx.stroke();
      ctx.strokeStyle = "black"; ctx.strokeRect(0,0,34,10);
      if (stale) { ctx.beginPath(); ctx.moveTo(30,0); ctx.lineTo(30,10); ctx.stroke(); }
      ctx.restore();
      return { expected: sampleWitnessedRectangleEdges("canvas",34,10), stale: sampleWitnessedRectangleEdges("canvas",30,10) };
    };
    const clean = paintWithGrid(false);
    const [a,, ,d,e,f] = window.__semioFrameTransformV1.get(canvas).matrix;
    const darkAt = (x,y) => {
      const pixels = ctx.getImageData(Math.floor(a*x+e)-1,Math.floor(d*y+f)-1,3,3).data;
      let min = 255; for (let i=0;i<pixels.length;i+=4) min=Math.min(min,pixels[i]); return min;
    };
    assert(darkAt(30,5) < darkAt(27,5), name + " grid is genuinely painted");
    const retained = paintWithGrid(true);
    assert(clean.stale[3] < clean.expected[3] * 0.5, name + " grid remains below the actual stroke");
    assert.equal(decideWitnessedRectangle(clean.expected, clean.stale), true, name + " grid is not stale stroke");
    assert.equal(decideWitnessedRectangle(retained.expected, retained.stale), false, name + " stale black edge is rejected");
    assert.equal(decideWitnessedRectangle([4,4,4,4], clean.stale), false, name + " weak reference refuses");
    canvas.width++;
    assert.equal(sampleWitnessedRectangleEdges("canvas",30,10), null, name + " resize");
    canvas.width--;
    assert.equal(sampleWitnessedRectangleEdges("canvas",30,10), null, name + " restored size remains invalid");
    ctx.setTransform(1,0,0,1,0,0); ctx.clearRect(0,0,canvas.width,canvas.height);
    assert.equal(sampleWitnessedRectangleEdges("canvas",30,10), null, name + " invalidation");
  }
});
