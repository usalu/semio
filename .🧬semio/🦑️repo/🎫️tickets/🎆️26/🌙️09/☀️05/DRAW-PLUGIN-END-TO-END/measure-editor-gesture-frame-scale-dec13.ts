/** 📏 Measure stable-frame transport on a deterministic 1,024-path drawing. */
import { strict as assert } from "node:assert";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { SplitFramePrototype } from "./editor-split-frame-prototype-dec13.ts";

const layers = Array.from({ length: 1024 }, (_, index) => ({
  id: `path:${index}`, groups: [{id:`g:${Math.floor(index / 16)}`}],
  transform: [1, 0, 0, 1, index % 32, Math.floor(index / 32)],
  fill: {kind:"solid",color:[0,0,0,1]}, visible: true,
  segments: [{kind:"move",to:[0,0]},{kind:"cubic",ctrl1:[2,0],ctrl2:[4,3],to:[4,4]},{kind:"close"}],
}));
const text = JSON.stringify(layers);
const baseHash = windowResourceTextDigest([text]);
const frames = 100;
const draw = (tick:number) => [1,0,0,1,80+tick,60+tick];
const prefix = [{id:"meta:utility",role:"meta",utility:"selectDirect"},{id:"artboard",role:"overlay"}];
const trailing = [{id:"selection",role:"overlay"}];
const target = layers.length-1;
function runFull() {
  let total=0,last="";
  const start=performance.now();
  for(let tick=0;tick<frames;tick++){
    const updated=[...layers]; updated[target] = {...layers[target]!, transform:draw(tick)};
    const payload=JSON.stringify([...prefix,...updated,...trailing]); total+=Buffer.byteLength(payload);
    last=JSON.stringify(JSON.parse(payload)[target+prefix.length].transform);
  }
  return {bytes:total,ms:performance.now()-start,last};
}
function runRetained() {
  const renderer=new SplitFramePrototype();
  let total=Buffer.byteLength(text),last="";
  const start=performance.now();
  for(let tick=0;tick<frames;tick++){
    const frame=JSON.stringify({kind:"canvas-frame-v1",baseHash,leading:prefix,patches:[{id:layers[target]!.id,transform:draw(tick)}],trailing});
    total+=Buffer.byteLength(frame);
    const parsed=renderer.prepare(text,baseHash,frame);
    assert.ok(parsed);
    const materialized=Array.from(parsed.layers());
    assert.equal(materialized.length,layers.length+prefix.length+trailing.length);
    last=JSON.stringify(materialized[target+prefix.length]?.transform);
  }
  return {bytes:total,ms:performance.now()-start,last,baseParses:renderer.baseParses};
}
const full=runFull(),retained=runRetained();
assert.equal(full.last,retained.last);
assert.equal(retained.last,JSON.stringify(draw(frames-1)));
assert.equal(retained.baseParses,1);
assert.ok(retained.bytes<full.bytes);
console.log(JSON.stringify({layers:layers.length,frames,baseBytes:Buffer.byteLength(text),full,retained}));
