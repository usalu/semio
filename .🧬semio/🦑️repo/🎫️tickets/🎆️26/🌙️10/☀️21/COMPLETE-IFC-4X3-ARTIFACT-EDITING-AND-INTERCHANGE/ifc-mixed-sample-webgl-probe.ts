/** 🖥️ Compares real Chromium multisample pixels to the independent raster fixture. */
import assert from "node:assert/strict";
import type {Page} from "playwright";
import spec from "./ifc-mixed-sample-raster-case.json";
import original from "./ifc-texture-mixed-canvas-case.json";
import {rasterizeMixedSamples,type MixedSampleScene} from "./ifc-mixed-sample-raster.ts";

function expected(scene:MixedSampleScene):Uint8ClampedArray{
 const raster=rasterizeMixedSamples(scene);
 let result=raster.next();
 while(!result.done)result=raster.next();
 return result.value;
}

function sourceCase(axis:"s"|"t"):MixedSampleScene{
 const [a,b,c,d,e,f]=original.affine,[u1,u2,v1,v2]=original.bounds;
 const corner=(u:number,v:number)=>[a!*u+c!*v+e!,b!*u+d!*v+f!,u,v] as const;
 const [left,top,right,bottom]=[corner(u1!,v1!),corner(u2!,v1!),corner(u2!,v2!),corner(u1!,v2!)];
 return {width:64,height:64,image:{width:original.width,height:original.height,rgba:original.pixels.flat()},
  layers:[{axis,vertices:[left,top,right]},{axis,vertices:[left,right,bottom]}]};
}

function safelyInside(x:number,y:number):boolean{
 const [a,b,c,d,e,f]=original.affine,[u1,u2,v1,v2]=original.bounds,det=a!*d!-b!*c!;
 for(const dx of [0.25,0.75])for(const dy of [0.25,0.75]){
  const X=x+dx-e!,Y=y+dy-f!,u=(d!*X-c!*Y)/det,v=(-b!*X+a!*Y)/det;
  if(u<=u1!||u>=u2!||v<=v1!||v>=v2!||Math.abs(u-Math.round(u))<1e-4||Math.abs(v-Math.round(v))<1e-4)return false;
 }
 return true;
}

/** 🎞️ Verifies both wrap modes and the shared-edge pixel from the original failure. */
export async function assertMixedWebGL(page:Page){
 const render=(scene:MixedSampleScene)=>page.evaluate(async scene=>{
  const url="/gpu-proof.js";
  const module=await import(url);
  return Array.from<number>(module.renderMixedSamplesWebGL(document.createElement("canvas"),scene));
 },scene);
 for(const axis of ["s","t"] as const){
  const scene=spec as unknown as MixedSampleScene,neutral={...scene,layers:scene.layers.map(layer=>({...layer,axis}))};
  const fixed=await render(neutral);
  assert.deepEqual(fixed,Array.from(expected(neutral)),axis+" neutral texture fixture");
  const actualSource=sourceCase(axis),known=expected(actualSource),observed=await render(actualSource);
  let count=0;
  for(let y=0;y<actualSource.height;y++)for(let x=0;x<actualSource.width;x++){
   if(!safelyInside(x,y))continue;
   const at=(y*actualSource.width+x)*4;
   assert.deepEqual(observed.slice(at,at+4),Array.from(known.subarray(at,at+4)),JSON.stringify({axis,x,y}));
   count++;
  }
  assert.ok(count>1000);
  const knownEdge=(37*actualSource.width+28)*4;
  if(axis==="s")assert.deepEqual(observed.slice(knownEdge,knownEdge+4),[255,0,0,255]);
  console.log(JSON.stringify({gpu:true,axis,exactFixturePixels:fixed.length/4,originalSafePixels:count,originalEdge:observed.slice(knownEdge,knownEdge+4)}));
 }
}
