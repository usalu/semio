import {test} from "bun:test";
import {strict as assert} from "node:assert";
import {createCanvas,Path2D} from "@napi-rs/canvas";
import {CanvasEffectCache,drawSceneNode,paintCompositedLayers} from "../../🎨️paint/🟦️.ts";
import law from "../🧫️fixtures/🎨️paint/effect-transparent.json";

test("transparent normal effect scopes avoid filtering without suppressing masks",()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try{for(const row of law.cases){
  const [width,height]=law.canvas,canvas=()=>createCanvas(width!,height!).getContext("2d"),[x,y,w,h]=law.shape,ctx=canvas(),reference=canvas();
  const rect=(x:number,y:number,w:number,h:number)=>[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}];
  const background={segments:rect(0,0,width!,height!),fill:{color:[32/255,160/255,80/255,1]}},shape={segments:rect(x!,y!,w!,h!),fill:{color:[1,0,0,1]},groups:[{id:"scope",opacity:row.opacity,blendMode:row.blend,effect:{blur:law.blur}}]};
  const cache=new CanvasEffectCache(canvas as any,()=>{});let painted=0;
  paintCompositedLayers(ctx as any,[background,shape] as any,(target,node)=>{if(node.segments===shape.segments)painted++;drawSceneNode(target,node,new Map());},()=>canvas() as any,{cache,draft:false,stamp:""});
  reference.fillStyle=law.background;reference.fillRect(0,0,width!,height!);if(row.clears){reference.globalCompositeOperation="destination-in";reference.globalAlpha=0;reference.drawImage(createCanvas(width!,height!),0,0);}
  if(row.opacity===0)assert.deepEqual(ctx.getImageData(0,0,width!,height!).data,reference.getImageData(0,0,width!,height!).data,row.name);
  else assert.notDeepEqual(ctx.getImageData(0,0,width!,height!).data,reference.getImageData(0,0,width!,height!).data,row.name);
  assert.equal(painted,row.paints,`${row.name}: paint count`);assert.equal(cache.runs,row.filters,`${row.name}: filter count`);cache.clear();
 }}finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});

test("hiding an effect retires its cached surface and unhiding repaints it",()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try{
  const [width,height]=law.canvas,canvas=()=>createCanvas(width!,height!).getContext("2d"),ctx=canvas(),cache=new CanvasEffectCache(canvas as any,()=>{});let painted=0;
  const segments=[{kind:"move",to:[20,20]},{kind:"line",to:[80,20]},{kind:"line",to:[80,60]},{kind:"close"}];
  for(const [opacity,runs,expected] of [[1,1,1],[0,1,1],[1,2,2]] as const){
   const layer={segments,fill:{color:[1,0,0,1]},groups:[{id:"scope",opacity,blendMode:"normal",effect:{blur:law.blur}}]};
   paintCompositedLayers(ctx as any,[layer] as any,(target,node)=>{painted++;drawSceneNode(target,node,new Map());},()=>canvas() as any,{cache,draft:false,stamp:""});assert.equal(cache.runs,runs);assert.equal(painted,expected);
  }
  cache.clear();
 }finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});

test("skipping a nested transparent group preserves a visible sibling",()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");Object.assign(globalThis,{Path2D});
 try {
  const [width,height]=law.canvas,canvas=()=>createCanvas(width!,height!).getContext("2d"),ctx=canvas(),reference=canvas();
  const rect=(x:number)=>[{kind:"move",to:[x,10]},{kind:"line",to:[x+20,10]},{kind:"line",to:[x+20,30]},{kind:"line",to:[x,30]},{kind:"close"}];
  const parent={id:"parent",opacity:1,blendMode:"normal"},hidden={id:"hidden",opacity:0,blendMode:"normal",effect:{blur:law.blur}};
  const layers=[{segments:rect(10),fill:{color:[1,0,0,1]},groups:[parent,hidden]},{segments:rect(50),fill:{color:[0,0,1,1]},groups:[parent]}],cache=new CanvasEffectCache(canvas as any,()=>{});let painted=0;
  paintCompositedLayers(ctx as any,layers as any,(target,node)=>{painted++;drawSceneNode(target,node,new Map());},()=>canvas() as any,{cache,draft:false,stamp:""});
  reference.fillStyle="blue";reference.fillRect(50,10,20,20);assert.deepEqual(ctx.getImageData(0,0,width!,height!).data,reference.getImageData(0,0,width!,height!).data);assert.equal(painted,1);assert.equal(cache.runs,0);cache.clear();
 }finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});
