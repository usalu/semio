/** 🌐 Measures mixed repeat/clamp Canvas texels and clip seams under affine projection. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import Ajv from "ajv";
import {chromium,type Browser} from "playwright";
import {assertMixedWebGL} from "./ifc-mixed-sample-webgl-probe.ts";
import vector from "./ifc-texture-mixed-canvas-case.json";
import schema from "./ifc-texture-mixed-canvas-case.schema.json";
assert.ok(new Ajv({strict:true}).validate(schema,vector));
const cached=process.argv.includes("--cached");
const isolateClip=process.argv.includes("--isolate-clip");
const result=await Bun.build({entrypoints:[resolve(import.meta.dirname,cached?"ifc-texture-mixed-repeat-cache.ts":"ifc-texture-mixed-repeat-proof.ts")],target:"browser",format:"esm"});
assert.ok(result.success,result.logs.map(String).join("\n"));assert.equal(result.outputs.length,1);
const gpu=isolateClip?await Bun.build({entrypoints:[resolve(import.meta.dirname,"ifc-mixed-sample-webgl.ts")],target:"browser",format:"esm"}):undefined;
if(gpu)assert.ok(gpu.success&&gpu.outputs.length===1,gpu.logs.map(String).join("\n"));
if(process.argv.includes("--check")){console.log(JSON.stringify({cached,bundled:result.outputs[0]!.size}));process.exit(0);}
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){const path=new URL(request.url).pathname;if(path==="/gpu-proof.js"&&gpu)return new Response(gpu.outputs[0]!,{headers:{"Content-Type":"text/javascript"}});if(path==="/proof.js")return new Response(result.outputs[0]!,{headers:{"Content-Type":"text/javascript"}});if(path==="/")return new Response("<!doctype html><meta charset=utf-8><title>Mixed texture proof</title>",{headers:{"Content-Type":"text/html"}});return new Response(null,{status:404})}});
let browser:Browser|undefined;
try{
 console.log("mixed-browser-lane-start");
 browser=await chromium.launch(isolateClip?{args:["--enable-unsafe-swiftshader"]}:{});const page=await browser.newPage();page.setDefaultTimeout(10000);await page.goto(server.url.href);
 let gpuFailure:unknown;
 if(isolateClip)try{await assertMixedWebGL(page);}catch(error){gpuFailure=error;console.error(String(error));}
 for(const axis of ["s","t"] as const){
  const observed=await page.evaluate(async({axis,vector,isolateClip})=>{
   const proof=await import("/proof.js");const image=document.createElement("canvas");image.width=vector.width;image.height=vector.height;
   image.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(vector.pixels.flat()),vector.width,vector.height),0,0);
   const target=document.createElement("canvas");target.width=160;target.height=160;const ctx=target.getContext("2d")!;
   const paint=proof.createMixedRepeatPainter?.(ctx,image,axis)??(box=>proof.paintMixedRepeat(ctx,image,axis,box));
   const [minU,maxU,minV,maxV]=vector.bounds,box={minU,maxU,minV,maxV},triangles=[[[minU,minV],[maxU,minV],[maxU,maxV]],[[minU,minV],[maxU,maxV],[minU,maxV]]];
   for(const triangle of triangles){ctx.save();ctx.setTransform(...vector.affine);ctx.beginPath();ctx.moveTo(...triangle[0]);ctx.lineTo(...triangle[1]);ctx.lineTo(...triangle[2]);ctx.closePath();ctx.clip();if(!paint(box))throw Error("mixed painter refused");ctx.restore()}
   const baseline=(mode:"whole"|"solid")=>{
    const canvas=document.createElement("canvas");canvas.width=target.width;canvas.height=target.height;
    const context=canvas.getContext("2d")!;context.setTransform(...vector.affine);
    if(mode==="whole"){
     const painter=proof.createMixedRepeatPainter?.(context,image,axis)??(box=>proof.paintMixedRepeat(context,image,axis,box));
     context.beginPath();context.rect(minU,minV,maxU-minU,maxV-minV);context.clip();if(!painter(box))throw Error("whole painter refused");
    }else{
     context.fillStyle="#ff0000";
     for(const triangle of triangles){context.beginPath();context.moveTo(...triangle[0]);context.lineTo(...triangle[1]);context.lineTo(...triangle[2]);context.closePath();context.fill();}
    }
    return context;
   };
   const whole=isolateClip?baseline("whole"):undefined,solid=isolateClip?baseline("solid"):undefined;
   const [a,b,c,d,e,f]=vector.affine,det=a*d-b*c,values=[];
   for(let y=2;y<158;y++)for(let x=2;x<158;x++){
    const dx=x+.5-e,dy=y+.5-f,u=(d*dx-c*dy)/det,v=(-b*dx+a*dy)/det;
    if(u<=minU+.2||u>=maxU-.2||v<=minV+.2||v>=maxV-.2)continue;
    const repeated=axis==="s"?u:v,clamped=axis==="s"?v:u,limit=axis==="s"?vector.height:vector.width;
    const repeatGap=Math.abs(repeated-Math.round(repeated));if(repeatGap<.2)continue;
    const interiorGap=clamped>0&&clamped<limit?Math.abs(clamped-Math.round(clamped)):1;
    const lower=Math.abs(clamped)<vector.seamTolerance,upper=Math.abs(clamped-limit)<vector.seamTolerance;
    const diagonal=minV+(u-minU)*(maxV-minV)/(maxU-minU),clipSeam=Math.abs(v-diagonal)<vector.seamTolerance;
    const safe=!lower&&!upper&&!clipSeam&&interiorGap>.2&&Math.abs(clamped)>.3&&Math.abs(clamped-limit)>.3;
    if(!(safe||lower||upper||clipSeam))continue;
    if(!lower&&!upper&&interiorGap<.2)continue;
    values.push({x,y,u,v,lower,upper,clipSeam,safe,pixel:Array.from(ctx.getImageData(x,y,1,1).data),whole:whole&&Array.from(whole.getImageData(x,y,1,1).data),solidAlpha:solid?.getImageData(x,y,1,1).data[3]});
   }
   return values;
  },{axis,vector,isolateClip});
  const mod=(v:number,n:number)=>((Math.floor(v)%n)+n)%n,clamp=(v:number,n:number)=>Math.min(n-1,Math.max(0,Math.floor(v)));
  const counts={safe:0,lowerBefore:0,lowerAfter:0,upperBefore:0,upperAfter:0,clip:0,transparent:0,opaque:0};
  const reduced:number[]=[];
  for(const sample of observed){
   const {u,v,pixel}=sample,coord=axis==="s"?v:u,limit=axis==="s"?vector.height:vector.width;
   const i=axis==="s"?mod(u,vector.width):clamp(u,vector.width),j=axis==="s"?clamp(v,vector.height):mod(v,vector.height);
   const expected=vector.pixels[i+j*vector.width]!;const detail=JSON.stringify({axis,x:sample.x,y:sample.y,u,v,lower:sample.lower,upper:sample.upper,clip:sample.clipSeam,expected,pixel});
   if(isolateClip){
    assert.deepEqual(sample.whole,expected,detail);
    if(pixel[3]!==expected[3]){
     assert.ok(sample.clipSeam,detail);
     assert.equal(expected[3],255,detail);
     assert.ok(sample.solidAlpha!==undefined&&sample.solidAlpha<255&&Math.abs(pixel[3]!-sample.solidAlpha)<=1,detail);
     assert.deepEqual(pixel.slice(0,3),expected.slice(0,3),detail);
     reduced.push(pixel[3]!);
    }else assert.deepEqual(pixel,expected,detail);
   }else assert.deepEqual(pixel,expected,detail);
   if(sample.safe)counts.safe++;if(sample.lower)counts[coord<0?"lowerBefore":"lowerAfter"]++;if(sample.upper)counts[coord<limit?"upperBefore":"upperAfter"]++;if(sample.clipSeam)counts.clip++;
   if(expected[3]===0)counts.transparent++;else counts.opaque++;
  }
  for(const [name,count] of Object.entries(counts))assert.ok(count>0,axis+" missing "+name);
  if(isolateClip)assert.ok(reduced.length>0,axis+" did not reproduce a solid-fill clip seam");
  console.log(JSON.stringify({axis,cached,samples:observed.length,counts,...isolateClip?{solidFillMatches:reduced.length,alphaRange:[Math.min(...reduced),Math.max(...reduced)]}:{}}));
 }
 if(gpuFailure)throw gpuFailure;
}finally{await browser?.close();await server.stop(true)}
