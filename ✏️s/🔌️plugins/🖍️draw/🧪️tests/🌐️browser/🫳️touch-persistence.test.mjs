import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "bun:test";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import fixture from "./🫳️touch-persistence.json" with { type: "json" };
import { verifyTouchPersistenceV1 } from "./🫳️touch-persistence.mjs";

async function mountedDraw(change) {
  const events=[];
  let reopened=false;
  const [width,height]=fixture.extent;
  const canvas=createCanvas(width,height),context=canvas.getContext("2d");
  const image=context.createImageData(width,height);
  image.data.set(fixture.rgba);
  context.putImageData(image,0,0);
  const png=canvas.toBuffer("image/png");
  const independentlyDecoded=createCanvas(width,height).getContext("2d");
  independentlyDecoded.drawImage(await loadImage(png),0,0);
  const rgba=independentlyDecoded.getImageData(0,0,width,height).data;
  return { events, draw:{
    counts:async count=>{assert.equal(count,2);events.push("count");},
    saved:async()=>{
      events.push("saved");
      assert(reopened,"The document must be read after reloading");
      const layers=structuredClone(fixture.layers);
      if(change==="geometry")layers[1].rect.x++;
      return JSON.stringify({layers});
    },
    exportPngFrame:async filename=>{
      events.push(filename);
      let result={width,height,rgba};
      if(reopened&&change==="pixels"){const edited=rgba.slice();edited[0]++;result={...result,rgba:edited};}
      if(reopened&&change==="dimensions")result={...result,width:1,height:4};
      return result;
    },
  }, barrier:{
    settle:async()=>events.push("settle"),
    reload:async()=>{
      assert.equal(events.at(-1),"settle");
      events.push("reload");
      if(change==="pin")throw Error("The new tab no longer serves the pinned manifest");
      reopened=true;
    },
  }};
}

test("touch persistence verifies saved geometry and independently decoded PNG across reload",async()=>{
 const {draw,barrier,events}=await mountedDraw();
 const result=await verifyTouchPersistenceV1(draw,fixture.layers,barrier);
 assert.deepEqual(events,["touch-before-reload.png","settle","reload","count","saved","touch-after-reload.png"]);
 assert.deepEqual(result,{layers:2,export:{width:2,height:2,sha256:createHash("sha256").update(Uint8Array.from(fixture.rgba)).digest("hex")}});
});

for(const [change,message] of [["geometry",/exact authored touch geometry/],["dimensions",/pixels and dimensions/],["pixels",/pixels and dimensions/],["pin",/pinned manifest/]])test("touch persistence refuses changed "+change,async()=>{
 const {draw,barrier,events}=await mountedDraw(change);
 await assert.rejects(verifyTouchPersistenceV1(draw,fixture.layers,barrier),message);
 if(change==="pin")assert.deepEqual(events,["touch-before-reload.png","settle","reload"]);
});
