/** 🌐 Verifies the production painter's virtual repeating sampler at independent pixel landmarks. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { buildTextureRepeatExperiment } from "./ifc-texture-repeat-render-overlay.ts";

const script=await buildTextureRepeatExperiment();
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
 const path=new URL(request.url).pathname;
 if(path==="/render.js")return new Response(script,{headers:{"Content-Type":"text/javascript"}});
 if(path==="/")return new Response("<!doctype html><meta charset=utf-8><title>IFC texture sampler</title>",{headers:{"Content-Type":"text/html"}});
 return new Response(null,{status:404});
}});
const browser=await chromium.launch();
const samples=[[4,4],[12,4],[20,4],[4,12],[12,12],[4,20],[20,20]];
const image=[[255,0,0,255],[0,255,0,255],[0,0,255,255],[255,255,0,255]];
try{
 const page=await browser.newPage();
 await page.goto(server.url.href);
 for(const origin of [[0,0],[-3,-1]]){
  const pixels=await page.evaluate(async({samples,image,origin})=>{
   const {paintTexture}=await import("/render.js");
   const tile=document.createElement("canvas");tile.width=2;tile.height=2;
   tile.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(image.flat()),2,2),0,0);
   const target=document.createElement("canvas");target.width=64;target.height=64;
   const ctx=target.getContext("2d")!,points=[[0,0,0],[64,0,0],[0,64,0]];
   ctx.beginPath();ctx.moveTo(0,0);ctx.lineTo(64,0);ctx.lineTo(0,64);ctx.closePath();
   const [u,v]=origin;
   const texture={image:tile,corners:[[u,v],[u+8,v],[u,v+8]],repeatBoth:true};
   const create=ctx.createPattern.bind(ctx);
   let patterns=0;
   ctx.createPattern=(...args)=>{patterns++;return create(...args);};
   for(let draw=0;draw<2;draw++)if(!paintTexture(ctx,points,texture,0))throw Error("repeat paint refused");
   if(patterns!==1)throw Error("repeat pattern was not reused");
   return samples.map(([x,y])=>Array.from(ctx.getImageData(x,y,1,1).data));
  },{samples,image,origin});
  const mod=(coordinate:number)=>(Math.floor(coordinate)%2+2)%2;
  const expected=samples.map(([x,y])=>image[mod(origin[0]!+(x!+0.5)/8)+2*mod(origin[1]!+(y!+0.5)/8)]);
  assert.deepEqual(pixels,expected);
  console.log(JSON.stringify({origin,samples,pixels}));
 }

 const rotated=await page.evaluate(async (image)=>{
  const {paintTexture}=await import("/render.js");
  const tile=document.createElement("canvas");tile.width=2;tile.height=2;
  tile.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(image.flat()),2,2),0,0);
  const target=document.createElement("canvas");target.width=876;target.height=540;
  const ctx=target.getContext("2d")!,cos=Math.cos(.7),sin=Math.sin(.7),pitch=Math.sin(.5),factor=540*.35;
  const project=([x,y]:number[])=>[438+(cos*x!-sin*y!)*factor,270+pitch*(sin*x!+cos*y!)*factor,0];
  const points=[[-1,-1],[1,-1],[1,1],[-1,1]].map(project),uv=[[0,0],[4,0],[4,4],[0,4]];
  for(const ids of [[0,1,2],[0,2,3]]){
   const triangle=ids.map(i=>points[i]!);
   ctx.beginPath();ctx.moveTo(triangle[0]![0]!,triangle[0]![1]!);
   ctx.lineTo(triangle[1]![0]!,triangle[1]![1]!);ctx.lineTo(triangle[2]![0]!,triangle[2]![1]!);ctx.closePath();
   if(!paintTexture(ctx,triangle,{image:tile,corners:ids.map(i=>uv[i]!),repeatBoth:true},0))throw Error("rotated repeat refused");
  }
  return [-.75,-.25,.25,.75].flatMap(y=>[-.75,-.25,.25,.75].map(x=>{
   const [px,py]=project([x,y+.11]).map(Math.round);
   const cx=(px!+.5-438)/factor,cy=(py!+.5-270)/(pitch*factor);
   return {coordinates:[cos*cx+sin*cy,-sin*cx+cos*cy],pixel:Array.from(ctx.getImageData(px!,py!,1,1).data)};
  }));
 },image);
 for(const {coordinates:[x,y],pixel} of rotated){
  const expected=image[(Math.floor(2*(x!+1))%2)+2*(Math.floor(2*(y!+1))%2)];
  assert.deepEqual(pixel,expected,JSON.stringify({x,y}));
 }
 console.log(JSON.stringify({rotatedTexelSamples:rotated.length}));
}finally{await browser.close();await server.stop(true);}
