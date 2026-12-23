/** 🗂️ Shared layer-stack vectors checked against independent SVG mask compositing. */
import {expect,test,spyOn} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";
import bands from "./🧫️fixtures/🎞️bands.json";
import canvases from "./🧫️fixtures/🖼️canvas.json";
import schema from "../🧬️schema/🔣️.json";
import adjust from "../../../🎛️adjust/🧬️schema/🔣️.json";
import {CompositeJob} from "../../🟦️.ts";
import effects from "../../🧪️tests/🎛️effect-content/🔣️.json";
import type {Effect} from "../../../🎛️adjust/🟦️.ts";
import {RasterStackJob,type RasterStackLayer} from "../🟦️.ts";
const images=()=>Object.fromEntries(Object.entries(fixture.images).map(([key,image])=>[key,{...image,pixels:Uint8Array.from(image.pixels)}]));
const validate=new Ajv({strict:false,validateSchema:false}).addSchema({...adjust,$id:new URL(adjust.$id,schema.$id).href}).compile<{layers:RasterStackLayer[]}>(schema);
/** 🔏️ Admits one fixture layer list through the shared schema, so the job receives exactly the validated stack. */
const admitted=(layers:unknown):RasterStackLayer[]=>{const input={layers,images:fixture.images};if(!validate(input))throw new Error(JSON.stringify(validate.errors));return input.layers;};
for(const row of fixture.cases)test(row.name,async()=>{
  expect(validate({layers:row.layers,images:fixture.images})).toBe(true);
  const shapes=fixture.images.coverage.pixels.flatMap((_value,index,bytes)=>index%4?[]:[`<rect x="${index/4+row.svgMaskX}" width="1" height="1" fill="rgb(${Array(3).fill(row.invert?255-bytes[index]!*bytes[index+3]!/255:bytes[index]!*bytes[index+3]!/255).join(",")})"/>`]).join("");
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="3" height="1"><defs><mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="3" height="1" color-interpolation="sRGB">${row.invert?'<rect width="3" height="1" fill="white"/>':""}${shapes}</mask></defs><g opacity="${row.opacity}" mask="url(#m)"><rect width="3" height="1" fill="red"/>${row.layers[0]!.kind==="group"?'<rect width="3" height="1" fill="red"/>':""}</g></svg>`;
  const reference=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  for(const grant of [1,17,256]){
    const job=new RasterStackJob({layers:admitted(row.layers),images:images()});
    expect(()=>job.result()).toThrow();
    let done=false;
    for(let step=0;step<1000&&!done;step++)done=job.advance(grant).done;
    expect(done).toBe(true);
    const result=job.result();expect(result.origin).toEqual<readonly number[]>(row.origin);expect(result.image.width).toBe(3);expect(result.image.height).toBe(1);
    for(let pixel=0;pixel<3;pixel++){
      expect(result.image.pixels[pixel*4+3]).toBe(row.alpha[pixel]);
      expect(Math.abs(result.image.pixels[pixel*4+3]!-reference[pixel*4+3]!)).toBeLessThanOrEqual(1);
    }
  }
});
test("mask preparation is cancellable and never publishes a partial image",()=>{
  const job=new RasterStackJob({layers:admitted(fixture.cases[0]!.layers),images:images()});
  expect(job.advance(1).done).toBe(false);job.cancel();
  expect(()=>job.result()).toThrow();expect(()=>job.advance(1)).toThrow();
});
const layer=():RasterStackLayer=>structuredClone(fixture.cases[0]!.layers[0]) as RasterStackLayer;
const finish=(job:RasterStackJob)=>{for(let i=0;i<10000;i++)if(job.advance(256).done)return job.result();throw new Error("Stack job did not finish");};
test("grants include deduplicated mask preparation with monotonic fixed totals",()=>{
  const first=layer(),second=layer();second.id="second";
  const job=new RasterStackJob({layers:[first,second],images:images()});
  let progress=job.advance(1);expect(progress).toEqual({completed:1,total:12,done:false});
  for(let completed=2;completed<=12;completed++){
    progress=job.advance(1);expect(progress).toEqual({completed,total:12,done:false});
  }
  while(!progress.done){progress=job.advance(1);expect(progress.completed).toBe(12);expect(progress.total).toBe(12);}expect(job.advance(1)).toEqual(progress);
});
test("layer metadata is owned while immutable image bytes remain borrowed",()=>{
  const source=layer(),assets=images();
  const job=new RasterStackJob({layers:[source],images:assets});
  source.transform.x=100;source.opacity=0;
  if(source.kind!=="pixel")throw new Error("Expected pixel fixture");
  source.mask!.invert=true;source.mask!.transform.x=100;assets.paint!.width=100;
  const result=finish(job);expect(result.origin).toEqual([0,0]);expect([...result.image.pixels].filter((_value,index)=>index%4===3)).toEqual([255,128,0]);
});
test("blank and empty documents publish transparent finite extents",()=>{
  const blank=layer();if(blank.kind!=="pixel")throw new Error("Expected pixel fixture");
  blank.imageKey=null;blank.mask=null;
  const result=finish(new RasterStackJob({layers:[blank],images:{}}));
  expect(result.empty).toBe(false);expect(result.image).toEqual({width:3,height:1,pixels:new Uint8Array(12)});
  const empty=finish(new RasterStackJob({layers:[],images:{}}));
  expect(empty).toEqual({empty:true,origin:[0,0],image:{width:1,height:1,pixels:new Uint8Array(4)}});
});
test("constant inverted and disabled masks preserve their distinct meaning",()=>{
  const source=layer();if(source.kind!=="pixel")throw new Error("Expected pixel fixture");
  source.mask!.imageKey=null;source.mask!.invert=true;
  expect(finish(new RasterStackJob({layers:[source],images:images()})).image.pixels).toEqual(new Uint8Array(12));
  source.mask!.enabled=false;
  expect(finish(new RasterStackJob({layers:[source],images:images()})).image.pixels).toEqual(images().paint!.pixels);
});
test("invalid identifiers transforms assets and grants are rejected",()=>{
  expect(()=>new RasterStackJob({layers:[layer(),layer()],images:images()})).toThrow();
  const singular=layer();singular.transform.a=0;
  expect(()=>new RasterStackJob({layers:[singular],images:images()})).toThrow();
  expect(()=>new RasterStackJob({layers:[layer()],images:{}})).toThrow();
  const job=new RasterStackJob({layers:[layer()],images:images()});
  for(const grant of [0,-1,1.5,NaN,1048577])expect(()=>job.advance(grant)).toThrow();
  expect(finish(job).image.width).toBe(3);
});
test("blank pixels remain valid at the maximum group depth",()=>{
  let source=layer();if(source.kind!=="pixel")throw new Error("Expected pixel fixture");source.imageKey=null;source.mask=null;
  for(let depth=0;depth<32;depth++)source={kind:"group",id:`group-${depth}`,visible:true,opacity:1,blendMode:"normal",transform:{x:0.0,y:0.0,a:1.0,b:0.0,c:-0.0,d:1.0},children:[source]};
  const result=finish(new RasterStackJob({layers:[source],images:{}}));expect(result.image.pixels).toEqual(new Uint8Array(12));
});

test("raster stack waits for actual compositor retirement before publication",()=>{
  const original=CompositeJob.prototype.intoRetirement;
  for(const row of fixture.cases)for(const grant of [1,7,4096]){
    const source={layers:admitted(row.layers),images:images()},before=structuredClone(source),job=new RasterStackJob(source),state=job as any;let closed:any=null,work=0,adopted=0;
    const spy=spyOn(CompositeJob.prototype,"intoRetirement").mockImplementation(function(this:CompositeJob){adopted++;closed=original.call(this);expect(closed.output).not.toBeNull();const advance=closed.job.advance.bind(closed.job);closed.job.advance=(unit:number)=>{expect(unit).toBe(1);expect(state.composite).toBeNull();expect(state.output).toBe(closed.output);expect(()=>job.result()).toThrow();const p=advance(unit);expect(p.work-work).toBe(1);work=p.work;return p;};return closed;});
    try{let done=false;for(let at=0;at<10000;at++){const p=job.advance(grant);if(p.done){done=true;break;}}expect(done).toBe(true);expect(adopted).toBe(1);expect(work).toBeGreaterThanOrEqual(5);expect(closed.job.terminalIsEmpty()).toBe(true);expect(state.compositeRetirement).toBeNull();expect(job.result().image).toBe(closed.output);expect(source).toEqual(before);}finally{spy.mockRestore();}
  }
});

test("the odd-sized band canvas matches libvips at every probe",async()=>{
  const {width,height,layers,probes}=bands;
  const solid=(row:typeof layers[number])=>Uint8Array.from(Array.from({length:row.width*row.height},()=>row.rgba).flat());
  const reference=await sharp({create:{width,height,channels:4,background:{r:0,g:0,b:0,alpha:0}}})
    .composite(layers.map(row=>({input:Buffer.from(solid(row)),raw:{width:row.width,height:row.height,channels:4 as const},left:row.left,top:row.top})))
    .raw().toBuffer();
  const job=new RasterStackJob({
    images:Object.fromEntries(layers.map(row=>[row.key,{width:row.width,height:row.height,pixels:solid(row)}])),
    layers:layers.map(row=>({id:row.key,visible:true,opacity:1,blendMode:"normal",transform:{x:row.left+row.width/2-width/2,y:row.top+row.height/2-height/2,a:1,b:0,c:0,d:1},mask:null,kind:"pixel",imageKey:row.key,width:null,height:null})) as RasterStackLayer[],
  });
  while(!job.advance(65536).done){}
  const {image}=job.result();
  expect([image.width,image.height]).toEqual([width,height]);
  for(const probe of probes){
    const at=(probe.y*width+probe.x)*4;
    expect([...image.pixels.subarray(at,at+4)]).toEqual(probe.rgba);
    probe.rgba.forEach((value,channel)=>expect(Math.abs(reference[at+channel]!-value)).toBeLessThanOrEqual(1));
  }
});

test("effect layers of a stack give the bytes of the compositor cases",()=>{
  const transform={x:0,y:0,a:1,b:0,c:0,d:1},common={visible:true,blendMode:"normal" as const,transform};
  for(const row of effects.cases){
    const image=effects.images[row.image as keyof typeof effects.images];
    const stack:RasterStackLayer[]=[{...common,id:"base",opacity:1,kind:"pixel",imageKey:"base"},{...common,id:"effect",opacity:row.opacity,kind:"effect",effect:row.effect as Effect}];
    expect(validate({layers:stack,images:fixture.images})).toBe(true);
    expect([...finish(new RasterStackJob({layers:stack,images:{base:{width:image.width,height:image.height,pixels:Uint8Array.from(image.pixels)}}})).image.pixels]).toEqual(row.expected);
  }
});

/** 🖼️ Cuts the canvas out of the first image placed on a transparent sheet by libvips; a clipping layer above restricts it with `dest-in`. */
async function canvasOracle(row:(typeof canvases.cases)[number]):Promise<Buffer> {
  const {x,width,height}=row.canvas,margin=8,raw={width:2,height:1,channels:4 as const};
  if(!row.layers.length)return Buffer.alloc(width*height*4);
  const bytes=(key:string)=>Buffer.from(canvases.images[key as keyof typeof canvases.images].pixels);
  const [base,clipped]=row.layers;
  let pixels=bytes(base!.imageKey);
  if(clipped)pixels=await sharp(bytes(clipped.imageKey),{raw}).composite([{input:pixels,raw,blend:"dest-in"}]).raw().toBuffer();
  const sheet=await sharp(pixels,{raw}).extend({left:margin,right:margin,background:{r:0,g:0,b:0,alpha:0}}).raw().toBuffer();
  return sharp(sheet,{raw:{width:2+2*margin,height,channels:4}}).extract({left:margin+x+1,top:0,width,height}).raw().toBuffer();
}
for(const row of canvases.cases)test(row.name,async()=>{
  const layers=row.layers as unknown as RasterStackLayer[];
  expect(validate({layers,images:canvases.images,canvas:row.canvas})).toBe(true);
  const pixels=Object.fromEntries(Object.entries(canvases.images).map(([key,image])=>[key,{...image,pixels:Uint8Array.from(image.pixels)}]));
  const job=new RasterStackJob({layers,images:pixels,canvas:row.canvas});
  while(!job.advance(16).done){}
  const result=job.result();
  expect([result.image.width,result.image.height,result.empty]).toEqual([row.canvas.width,row.canvas.height,row.empty]);
  expect(result.origin).toEqual<readonly number[]>([row.canvas.x,row.canvas.y]);
  expect([...result.image.pixels]).toEqual(row.expected);
  const oracle=await canvasOracle(row);
  for(let at=0;at<oracle.length;at+=4){expect(Math.abs(row.expected[at+3]!-oracle[at+3]!)).toBeLessThanOrEqual(1);if(row.expected[at+3]!==0)for(let c=0;c<3;c++)expect(Math.abs(row.expected[at+c]!-oracle[at+c]!)).toBeLessThanOrEqual(1);}
});
