import {test} from "bun:test";
import {strict as assert} from "node:assert";
import {createCanvas,Path2D} from "@napi-rs/canvas";
import {CanvasEffectCache,drawSceneNode,effectFilter,paintCompositedLayers,surfaceEffect} from "../../🎨️paint/🟦️.ts";
import law from "../🧫️fixtures/🎨️paint/effect-fractional.json";

test("cached effect preserves fractional camera placement and visible shadow",()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try {for(const row of law.cases){
  const [width,height]=law.size,canvas=()=>createCanvas(width!,height!).getContext("2d"),[x,y,w,h]=row.rect,segments=[{kind:"move",to:[x,y]},{kind:"line",to:[x!+w!,y]},{kind:"line",to:[x!+w!,y!+h!]},{kind:"line",to:[x,y!+h!]},{kind:"close"}];
  const layer={segments,fill:{color:[1,0,0,1]},groups:[{id:"scope",opacity:1,blendMode:"normal",effect:row.effect}]} as Parameters<typeof drawSceneNode>[1],direct=canvas(),actual=canvas(),camera=("camera" in row?row.camera:[1,0,0,1,0,0])!;
  direct.setTransform(...camera as [number,number,number,number,number,number]);actual.setTransform(...camera as [number,number,number,number,number,number]);
  direct.filter=effectFilter(surfaceEffect(row.effect as any,{a:camera[0]!,b:camera[1]!,c:camera[2]!,d:camera[3]!}));drawSceneNode(direct as any,layer,new Map());
  const cache=new CanvasEffectCache(canvas as any,()=>{});paintCompositedLayers(actual as any,[layer],(ctx,node)=>drawSceneNode(ctx,node,new Map()),()=>canvas() as any,{cache,draft:false,stamp:""});
  const a=direct.getImageData(0,0,width!,height!).data,b=actual.getImageData(0,0,width!,height!).data;let affected=0,different=0;
  for(let i=3;i<a.length;i+=4){if(a[i]!>5||b[i]!>5)affected++;if(Math.abs(a[i]!-b[i]!)>10)different++;}
  assert.ok(affected>0,row.name);assert.ok(different<=Math.max(4,affected*.02),`${row.name}: ${different} of ${affected} pixels differ`);cache.clear();
 }}finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});

test("fractional panning reuses the filtered surface without a whole-pixel jump",()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try {
  const row=law.cases.find(row=>row.name==="fractional zoom and offset")!,[width,height]=law.size,canvas=()=>createCanvas(width!,height!).getContext("2d"),[x,y,w,h]=row.rect;
  const layer={segments:[{kind:"move",to:[x,y]},{kind:"line",to:[x!+w!,y]},{kind:"line",to:[x!+w!,y!+h!]},{kind:"line",to:[x,y!+h!]},{kind:"close"}],fill:{color:[1,0,0,1]},groups:[{id:"scope",opacity:1,blendMode:"normal",effect:row.effect}]} as Parameters<typeof drawSceneNode>[1];
  const ctx=canvas(),cache=new CanvasEffectCache(canvas as any,()=>{});
  for(const [tx,ty] of [[12.3,9.7],[12.6,9.4]]) {
   ctx.setTransform(1,0,0,1,0,0);ctx.clearRect(0,0,width!,height!);ctx.setTransform(.7,0,0,.7,tx!,ty!);
   paintCompositedLayers(ctx as any,[layer],(target,node)=>drawSceneNode(target,node,new Map()),()=>canvas() as any,{cache,draft:false,stamp:""});
   const reference=canvas();reference.setTransform(.7,0,0,.7,tx!,ty!);reference.filter=effectFilter(surfaceEffect(row.effect as any,{a:.7,b:0,c:0,d:.7}));drawSceneNode(reference as any,layer,new Map());
   const a=ctx.getImageData(0,0,width!,height!).data,b=reference.getImageData(0,0,width!,height!).data;let affected=0,different=0;for(let i=3;i<a.length;i+=4){if(a[i]!>5||b[i]!>5)affected++;if(Math.abs(a[i]!-b[i]!)>10)different++;}assert.ok(affected>0);assert.ok(different<=Math.max(4,affected*.02),`${different} of ${affected} pixels differ`);
  }
  assert.equal(cache.runs,1);cache.clear();
 }finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});
