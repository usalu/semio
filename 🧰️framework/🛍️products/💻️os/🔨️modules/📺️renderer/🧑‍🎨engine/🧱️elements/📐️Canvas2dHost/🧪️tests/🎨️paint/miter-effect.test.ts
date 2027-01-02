import {test} from "bun:test";
import {strict as assert} from "node:assert";
import {createCanvas,Path2D} from "@napi-rs/canvas";
import sharp from "sharp";
import {canvasContentBox,createRetainedCanvasContentBox,CanvasEffectCache,drawSceneNode,paintCompositedLayers} from "../../🎨️paint/🟦️.ts";
import law from "../🧫️fixtures/🎨️paint/miter-effect.json";

test("effect surface retains the actual high-miter stroke",async()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try {
  const [width,height]=law.canvas,layer={segments:law.segments,stroke:{width:law.width,join:"miter",miterLimit:law.miterLimit,color:[1,0,0,1]},groups:[{id:"effect",opacity:1,blendMode:"normal",effect:{blur:0}}]} as Parameters<typeof drawSceneNode>[1];
  const raw=createCanvas(width!,height!),direct=raw.getContext("2d");drawSceneNode(direct as any,layer,new Map());
  const effect=createCanvas(width!,height!),ctx=effect.getContext("2d"),surface=()=>createCanvas(1,1).getContext("2d"),cache=new CanvasEffectCache(surface as any,()=>{});
  paintCompositedLayers(ctx as any,[layer],(target,node)=>drawSceneNode(target,node,new Map()),(_depth,w,h)=>createCanvas(w,h).getContext("2d") as any,{cache,draft:false,stamp:""});
  const expected=await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><path d="${law.svgPath}" fill="none" stroke="red" stroke-width="${law.width}" stroke-linejoin="miter" stroke-miterlimit="${law.miterLimit}"/></svg>`)).ensureAlpha().raw().toBuffer(),a=direct.getImageData(0,0,width!,height!).data,b=ctx.getImageData(0,0,width!,height!).data;
  const bounds=canvasContentBox([layer])!,retained=createRetainedCanvasContentBox();assert.deepEqual(retained([layer]),bounds);
  const smaller={...layer,stroke:{...layer.stroke!,miterLimit:4}};assert.notDeepEqual(retained([smaller]),bounds);assert.deepEqual(retained([layer]),bounds);
  let samples=0;for(let y=0;y<50;y++)for(let x=0;x<width!;x++){const at=(y*width!+x)*4;if(expected[at+3]!<250)continue;samples++;assert.ok(a[at+3]!>245,`direct tip at ${x},${y}`);assert.ok(b[at+3]!>245,`effect tip at ${x},${y}`);assert.ok(x>=bounds[0]&&x<bounds[2]&&y>=bounds[1]&&y<bounds[3],`bounds contain ${x},${y}`);}
  let antialiasedTip=0;for(let y=0;y<24;y++)for(let x=0;x<width!;x++){const at=(y*width!+x)*4;if(a[at+3]!<8)continue;antialiasedTip++;assert.ok(b[at+3]!+3>=a[at+3]!,`effect preserves tip at ${x},${y}`);}
  assert.ok(antialiasedTip>0);assert.ok(samples>=law.minimumTipPixels);cache.clear();
 } finally {if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});
