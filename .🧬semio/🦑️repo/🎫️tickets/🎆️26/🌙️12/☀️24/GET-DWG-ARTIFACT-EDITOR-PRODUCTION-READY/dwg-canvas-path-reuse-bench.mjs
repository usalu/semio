import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {preparedCanvasSource} from "./dwg-canvas-path-reuse.mjs";

const paint = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts");
Bun.plugin({name:"held canvas path candidate",setup(builder) {
  builder.onLoad({filter:/📐️Canvas2dHost[\\/]🎨️paint[\\/]🟦️\.ts$/u}, input => ({
    contents:preparedCanvasSource("paint",readFileSync(input.path,"utf8")),loader:"ts",
  }));
}});
const {createScenePathReader,drawSceneNode} = await import(paint);
globalThis.Path2D = class {constructor(svg) {this.svg=svg;}};
const context = {save(){},restore(){},transform(){},fill(){}};

/** 📐️ A fixed scene of synthetic multi-segment paths used for redraw timing. */
function makeScene(count) {
  return Array.from({length:count}, (_, index) => ({
    segments:Array.from({length:20},(_, x) => ({kind:x === 0 ? "move" : "line", to:[x,index]})),
    fill:{kind:"solid",color:[0,0,0,1]},
    transform:[1,0,0,1,0,0],
  }));
}

/** 🖍️ Measures one pass of the real painter with canvas and GPU work stubbed. */
function repaint(scene,reader) {
  const started=performance.now();
  const images=new Map();
  for (const layer of scene) drawSceneNode(context,layer,images,1,undefined,undefined,undefined,reader);
  return performance.now()-started;
}

/** 🧮️ Summarizes actual observed paint time, separately from constructor counts. */
function record(times) {
  const ordered=times.toSorted((a,b)=>a-b);
  return {medianMs:Number(((ordered[2]+ordered[3])/2).toFixed(3)),maxMs:Number(ordered.at(-1).toFixed(3))};
}

for (const count of [1_000,10_000]) {
  const scene=makeScene(count);
  const read=createScenePathReader();
  repaint(scene,undefined);
  globalThis.__semioCounters=Object.create(null);
  const coldMs=repaint(scene,read);
  const coldConstructs=globalThis.__semioCounters["canvas.path"] ?? 0;
  const samples={uncached:[],retained:[]};
  const builds={};
  for (let frame=0;frame<6;frame++) for (const [mode,reader] of (frame%2 ? [["retained",read],["uncached",undefined]] : [["uncached",undefined],["retained",read]])) {
    globalThis.__semioCounters=Object.create(null);
    samples[mode].push(repaint(scene,reader));
    builds[mode]=(builds[mode] ?? 0)+(globalThis.__semioCounters["canvas.path"] ?? 0);
  }
  if (coldConstructs!==count || builds.uncached!==count*6 || builds.retained!==0) throw Error("expected path construction counts differ");
  console.log(JSON.stringify({layers:count,samples:6,coldCache:{ms:Number(coldMs.toFixed(3)),builds:coldConstructs},uncached:{...record(samples.uncached),builds:builds.uncached},retained:{...record(samples.retained),builds:builds.retained}}));
}
