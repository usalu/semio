/** 🧫️ Original SVG pixel and XML laws use real caller-funded borrowed scenes and output owners. */
import {test,expect} from "bun:test";
import type {PathSegment} from "@semio-tech/framework/2d";
import Ajv from "ajv";
import sharp from "sharp";
import {DOMParser} from "@xmldom/xmldom";
import {RasterSceneJob} from "../../../../../../../../../🧬️schema/🎬️scene/📷️raster/🟦️.ts";
import {resolvedSceneInput} from "../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import {stock} from "../../../../../../../../../🧬️schema/🎬️scene/🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {SvgWriteJob,type SvgWriteLimits} from "../🟦️.ts";
import {SvgImportJob} from "../../../../../../../../📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts";
import {sampleFill,samplePattern} from "../../../../../../../../../🧬️schema/🎨️fill/🎨️sampling/🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json";
import inactiveMatte from "./🧫️fixtures/inactive-matte.json";
import schema from "../🧬️schema/🔣️.json";
import documents from "../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json";
import styles from "../../../../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json";
import {DocumentSceneJob,type DocumentSceneLimits,type DrawingSceneSource} from "../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🎟️owned/🟦️.ts";
import {ScenePlanCloseJob} from "../../../../../../../../../🧬️schema/🎬️scene/🧹️retire/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {bank,close as closeOwner,conserved} from "../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
import {drawingArtifactFixture,drawingLayersFixture} from "../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
const limits:SvgWriteLimits={viewBox:[0,0,2,1],maxOutputBytes:65536,maxWork:1e9};
function prepare(document:DrawingSceneSource,limits:DocumentSceneLimits,w:ReturnType<typeof bank>){const job=new DocumentSceneJob(document,limits,1e7);let done=false;for(let at=0;!done&&at<1e6;at++)done=w.run(job,work=>job.advance(1,work)).result.done;expect(done).toBe(true);const moved=job.intoRetirement();closeOwner(moved.job,w);if(moved.output===null)throw Error("Actual SVG scene preparation failed");return moved.output;}
function finish(job:SvgWriteJob,grant:number,w:ReturnType<typeof bank>){let work=0;for(let at=0;at<1e6;at++){const progress=w.run(job,ledger=>job.advance(grant,ledger),grant).result;expect(progress.work-work).toBeLessThanOrEqual(grant);work=progress.work;if(progress.done){const pages=job.result();return Buffer.concat(Array.from({length:pages.length},(_,index)=>{const page=pages.at(index);if(page===undefined)throw Error("Actual SVG output page absent");expect(page.length).toBeLessThanOrEqual(3072);return Buffer.from(page);}));}expect(()=>job.result()).toThrow();}throw Error("SVG writer failed to terminate");}
function close(job:SvgWriteJob,w:ReturnType<typeof bank>){const moved=job.intoRetirement();closeOwner(moved.job,w);if(moved.output!==null)closeOwner(moved.output,w);return moved;}
test("neutral authoritative SVG page writers match Sharp at every work grant",async()=>{
 const admitLimits=new Ajv({strict:true}).compile(schema);for(const row of rows)expect(admitLimits({viewBox:row.viewBox,maxOutputBytes:row.maxOutputBytes,maxWork:row.maxWork})).toBe(true);
 for(const row of rows)if(row.styles)expect(styles.some(style=>style.name===row.styles)).toBe(true);for(const row of rows)for(const grant of [1,7,4096]){const source=documents.find(item=>item.name===row.source);if(source===undefined)throw Error("Original SVG source absent");const style=styles.find(item=>item.name===row.styles),document={...drawingArtifactFixture(source.document),layers:drawingLayersFixture(style?.layers??source.document.layers)},before=structuredClone(document),w=bank(),owner=prepare(document,{...source.limits,maxNodes:16},w),plan=owner.borrow(),job=new SvgWriteJob(plan,{viewBox:[row.viewBox[0]!,row.viewBox[1]!,row.viewBox[2]!,row.viewBox[3]!],maxOutputBytes:row.maxOutputBytes,maxWork:row.maxWork}),svg=finish(job,grant,w),pixels=await sharp(svg).ensureAlpha().raw().toBuffer();expect(pixels.length).toBe(row.expected.length);for(let at=0;at<pixels.length;at++)expect(Math.abs(pixels[at]!-row.expected[at]!)).toBeLessThanOrEqual(row.channelTolerance);expect(document).toEqual(before);expect(new DOMParser().parseFromString(svg.toString(),"image/svg+xml").documentElement?.localName).toBe("svg");expect(close(job,w).output).not.toBeNull();expect(owner.borrow()).toBe(plan);closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}
});
test("shared authoritative image pixels become bounded PNG data pages without source copies",async()=>{
 const pixels=new Uint8Array([255,0,0,255,0,0,255,128]),image={width:2,height:1,pixels},plan:ScenePlanRead={assets:[{id:"image",image}],nodes:[{id:"i",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"image",width:2,height:1}}] satisfies ScenePlanNode[]},w=bank(),job=new SvgWriteJob(plan,limits),svg=finish(job,1,w),xml=new DOMParser().parseFromString(svg.toString(),"image/svg+xml"),href=xml.getElementsByTagName("image")[0]!.getAttributeNS("http://www.w3.org/1999/xlink","href");expect(href).toStartWith("data:image/png;base64,");expect([...await sharp(Buffer.from(href!.slice(href!.indexOf(",")+1),"base64")).ensureAlpha().raw().toBuffer()]).toEqual([...pixels]);const rendered=await sharp(svg).ensureAlpha().raw().toBuffer();for(let at=0;at<pixels.length;at++)expect(Math.abs(rendered[at]!-pixels[at]!)).toBeLessThanOrEqual(1);expect(plan.assets.at(0)!.image.pixels).toBe(pixels);expect(close(job,w).output).not.toBeNull();expect([...pixels]).toEqual([255,0,0,255,0,0,255,128]);conserved(w);
});
test("SVG preserves escaped Unicode identifiers and refuses unresolved text originals",()=>{const id='i<&"🙂',node:NonNullable<ReturnType<ScenePlanRead["nodes"]["at"]>>={id,sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[0,0,0,1]},stroke:null}},w=bank(),job=new SvgWriteJob({assets:[],nodes:[node]},limits),xml=new DOMParser().parseFromString(finish(job,1,w).toString(),"image/svg+xml");expect(xml.getElementsByTagName("g")[0]!.getAttribute("data-layer-id")).toBe(id);close(job,w);conserved(w);const plan:ScenePlanRead={assets:[],nodes:[{...node,content:{kind:"text",fontFamily:"anta",content:"Original 😀",x:4,y:5,size:10,fillRule:"nonzero",fill:null,stroke:null}}] satisfies ScenePlanNode[]},original=plan.nodes.at(0)!.content,other=bank(),bad=new SvgWriteJob(plan,limits);expect(()=>finish(bad,1,other)).toThrow(/resolved/);expect(plan.nodes.at(0)!.content).toBe(original);expect(close(bad,other).output).toBeNull();conserved(other);});
test("every public writer phase refuses cancellation or capacity without partial publication",async()=>{
 const source=documents.find(item=>item.name==="rectangle");if(source===undefined)throw Error("Original rectangle source missing");for(const stop of [0,1,7,40]){const w=bank(),owner=prepare(drawingArtifactFixture(source.document),source.limits,w),plan=owner.borrow(),job=new SvgWriteJob(plan,limits);if(stop)for(let at=0;at<stop;at++)w.run(job,work=>job.advance(1,work));job.cancel();expect(()=>job.result()).toThrow();expect(close(job,w).output).toBeNull();closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}for(const patch of [{maxOutputBytes:64},{maxWork:1},{viewBox:[0,0,0,1] as const}]){const w=bank(),owner=prepare(drawingArtifactFixture(source.document),source.limits,w),job=new SvgWriteJob(owner.borrow(),{...limits,...patch});expect(()=>finish(job,1,w)).toThrow();expect(close(job,w).output).toBeNull();closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}
});
test("conic and pattern paint render as the shared paint sampler defines them",async()=>{
 const square=[{kind:"move",to:[0,0]},{kind:"line",to:[8,0]},{kind:"line",to:[8,8]},{kind:"line",to:[0,8]},{kind:"close"}] satisfies PathSegment[];
 const tile=[255,0,0,255,0,255,0,255,0,0,255,255,255,255,0,255],image={width:2,height:2,pixels:new Uint8Array(tile)};
 const conic={kind:"conicGradient",cx:4,cy:4,angle:0,stops:[{offset:0,color:[1,0,0,1]},{offset:1,color:[0,0,1,1]}]} satisfies Parameters<typeof sampleFill>[0];
 const pattern={kind:"pattern",asset:"tile",width:4,height:4,transform:[1,0,0,1,0,0]} satisfies Parameters<typeof samplePattern>[0];
 const samples={width:2,height:2,samples:[0,4,8,12].map(at=>tile.slice(at,at+4))};
 for(const row of [{fill:conic,expected:(point:[number,number])=>sampleFill(conic,point),tolerance:6},{fill:pattern,expected:(point:[number,number])=>samplePattern(pattern,samples,point),tolerance:2}]){
  const plan={assets:[{id:"tile",image}],nodes:[{id:"painted",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:square,fillRule:"nonzero",fill:row.fill,stroke:null}}]} as unknown as ScenePlanRead,w=bank(),job=new SvgWriteJob(plan,{viewBox:[0,0,8,8],maxOutputBytes:1<<20,maxWork:1e9}),pixels=await sharp(finish(job,4096,w)).ensureAlpha().raw().toBuffer();
  for(let y=0;y<8;y++)for(let x=0;x<8;x++){if(row.fill.kind==="conicGradient"&&x>=4&&(y===3||y===4))continue;const expected=row.expected([x+0.5,y+0.5]);for(let channel=0;channel<4;channel++)expect(Math.abs(pixels[(y*8+x)*4+channel]!-expected[channel]!*255)).toBeLessThanOrEqual(row.tolerance);}
  close(job,w);conserved(w);
 }
});
test("a plain clip is written as clipPath and a scope effect as a filter",async()=>{
 const box=(x:number,y:number,size:number)=>[{kind:"move",to:[x,y]},{kind:"line",to:[x+size,y]},{kind:"line",to:[x+size,y+size]},{kind:"line",to:[x,y+size]},{kind:"close"}] satisfies PathSegment[];
 const node=(id:string,groups:object[],segments:PathSegment[],color:number[],transform=[1,0,0,1,0,0])=>({id,sourcePath:[0],lockedAncestors:0,groups,transform,visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments,fillRule:"nonzero",fill:{kind:"solid",color},stroke:null}});
 const group={id:"g",opacity:1,blendMode:"normal"},matte={id:"g#mask",opacity:1,blendMode:"maskAlpha"},nested={id:"n",opacity:1,blendMode:"normal"},effect={id:"e#effect",opacity:1,blendMode:"normal",effect:{blur:0,shadow:{dx:4,dy:0,blur:0,color:[0,0,1,1]}}};
 const plan={assets:[],nodes:[node("outside",[{...effect,id:"o#effect",effect:{blur:0,shadow:{dx:0,dy:20,blur:0,color:[1,1,0,1]}}}],box(0,-20,4),[0,0,0,1]),node("content",[group],box(0,0,8),[1,0,0,1]),node("shape",[group,matte,nested],box(0,0,4),[1,1,1,1],[1,0,0,1,2,2]),node("shadowed",[effect],box(8,0,4),[0,1,0,1])]} as unknown as ScenePlanRead;
 for(const grant of [1,4096]){
  const w=bank(),job=new SvgWriteJob(plan,{viewBox:[0,0,16,8],maxOutputBytes:65536,maxWork:1e9}),svg=finish(job,grant,w),xml=new DOMParser().parseFromString(svg.toString(),"image/svg+xml"),pixels=await sharp(svg).ensureAlpha().raw().toBuffer(),at=(x:number,y:number)=>[...pixels.subarray((y*16+x)*4,(y*16+x)*4+4)];
  expect(xml.getElementsByTagName("clipPath").length).toBe(1);expect(xml.getElementsByTagName("mask").length).toBe(0);expect(xml.getElementsByTagName("filter").length).toBe(2);
  expect(at(3,3)).toEqual([255,0,0,255]);expect(at(7,7)[3]).toBe(0);expect(at(9,1)).toEqual([0,255,0,255]);expect(at(13,1)).toEqual([0,0,255,255]);
  const source=svg.toString(),tall=source.replace('width="16" height="8" viewBox="0 0 16 8"','width="16" height="28" viewBox="0 -20 16 28"');expect(tall).not.toBe(source);
  const whole=await sharp(Buffer.from(tall)).ensureAlpha().raw().toBuffer();expect([...whole.subarray((21*16+1)*4,(21*16+1)*4+4)]).toEqual([255,255,0,255]);
  close(job,w);conserved(w);
 }
});
test("an object blur and a drop shadow together both show in the independent renderer",async()=>{
 const square=[{kind:"move",to:[4,4]},{kind:"line",to:[12,4]},{kind:"line",to:[12,12]},{kind:"line",to:[4,12]},{kind:"close"}] satisfies PathSegment[];
 const groups=[{id:"e#effect",opacity:1,blendMode:"normal",effect:{blur:1,shadow:{dx:18,dy:0,blur:0,color:[0,0,1,1]}}}];
 const plan={assets:[],nodes:[{id:"soft",sourcePath:[0],lockedAncestors:0,groups,transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:square,fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null}}]} as unknown as ScenePlanRead;
 const soft=(x:number,fill:string)=>`<g filter="url(#soft)"><rect x="${x}" y="4" width="8" height="8" fill="${fill}"/></g>`;
 const reference=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="16" viewBox="0 0 40 16"><defs><filter id="soft" filterUnits="userSpaceOnUse" x="0" y="0" width="40" height="16" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="1"/></filter></defs>${soft(22,"rgb(0,0,255)")}${soft(4,"rgb(255,0,0)")}</svg>`;
 const flat=(svg:Buffer)=>sharp(svg).flatten({background:"#ffffff"}).raw().toBuffer();
 const w=bank(),job=new SvgWriteJob(plan,{viewBox:[0,0,40,16],maxOutputBytes:65536,maxWork:1e9}),pixels=await flat(finish(job,4096,w)),expected=await flat(Buffer.from(reference));
 expect(pixels.length).toBe(expected.length);
 for(let at=0;at<pixels.length;at++)expect(Math.abs(pixels[at]!-expected[at]!)).toBeLessThanOrEqual(3);
 for(const x of [3,21]){const green=pixels[(8*40+x)*3+1]!;expect(green).toBeGreaterThan(20);expect(green).toBeLessThan(235);}
 close(job,w);conserved(w);
});

test("SVG inactive mattes preserve empty coverage",async()=>{
 const group={id:"g",opacity:1,blendMode:"normal"},mask={id:"g#mask",opacity:1,blendMode:"maskAlpha"};
 const node=(id:string,groups:object[],opacity:number,visible:boolean)=>({id,sourcePath:[0],lockedAncestors:0,groups,transform:[1,0,0,1,0,0],visible,opacity,blendMode:"normal",content:{kind:"path",segments:inactiveMatte.segments,fillRule:"nonzero",fill:{kind:"solid",color:[1,1,1,1]},stroke:null}});
 for(const row of inactiveMatte.cases){const plan={assets:[],nodes:[node("content",[group],1,true),node("matte",[group,mask],row.opacity,row.visible),...("extraVisible" in row&&row.extraVisible?[node("matte2",[group,mask],1,true)]:[])]} as unknown as ScenePlanRead,w=bank(),job=new SvgWriteJob(plan,{viewBox:inactiveMatte.viewBox as [number,number,number,number],maxOutputBytes:65536,maxWork:1e9});
  const svg=finish(job,4096,w),pixels=await sharp(svg).ensureAlpha().raw().toBuffer(),raster=new RasterSceneJob(resolvedSceneInput(plan,{width:8,height:8,origin:[0,0],tolerance:.05,maxPixels:1000,maxSourceBytes:1000}));let done=false;while(!done)done=raster.advance(4096,stock(4096)).done;expect([...pixels]).toEqual([...raster.result().pixels]);expect([...pixels.subarray(0,4)]).toEqual(row.expected);const doc=new DOMParser().parseFromString(svg.toString(),"image/svg+xml");expect(doc.getElementsByTagName("clipPath").length).toBe(1);close(job,w);conserved(w);}
});

for(const [mediaType,orientation] of [["image/webp",1],["image/webp",6],["image/jpeg",6],["image/png",6]] as const){
 test(`SVG exports ${mediaType} orientation ${orientation} as an editable PNG image`,async()=>{
  const expected=new Uint8Array([255,0,0,255,0,0,255,255]);
  const raw=orientation===1?{width:2,height:1,channels:4 as const}:{width:1,height:2,channels:4 as const};
  const stored=orientation===1?expected:new Uint8Array([0,0,255,255,255,0,0,255]);
  const encoder=sharp(stored,{raw}).withMetadata({orientation});
  const source=await (mediaType==="image/webp"?encoder.webp({lossless:true}):mediaType==="image/png"?encoder.png():encoder.jpeg({quality:100,chromaSubsampling:"4:4:4"})).toBuffer();
  const upright=await sharp(source).autoOrient().ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([upright.info.width,upright.info.height]).toEqual([2,1]);
  if(mediaType!=="image/jpeg")expect([...upright.data]).toEqual([...expected]);
  const pixels=new Uint8Array(upright.data),image={width:2,height:1,pixels};
  const picture={width:2,height:1,mediaType,orientation,bytes:new Uint8Array(source)};
  const plan={assets:[{id:"image",image,picture}],nodes:[{id:"i",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"image",width:2,height:1}}]} as unknown as ScenePlanRead;
  const w=bank(),job=new SvgWriteJob(plan,limits),svg=finish(job,4096,w),xml=new DOMParser().parseFromString(svg.toString(),"image/svg+xml"),element=xml.getElementsByTagName("image")[0]!,href=element.getAttributeNS("http://www.w3.org/1999/xlink","href");
  expect(href).toStartWith("data:image/png;base64,");
  expect(element.getAttribute("transform")).toBeNull();
  expect([...await sharp(Buffer.from(href!.slice(href!.indexOf(",")+1),"base64")).ensureAlpha().raw().toBuffer()]).toEqual([...pixels]);
  expect([...await sharp(svg).ensureAlpha().raw().toBuffer()]).toEqual([...pixels]);
  const previous=Reflect.get(globalThis,"DOMParser");
  Reflect.set(globalThis,"DOMParser",DOMParser);
  try{
   const imported=new SvgImportJob(svg.toString(),"webp-round-trip");
   for(let turn=0;turn<1_000&&!imported.step(8).done;turn++){}
   expect(Object.values(imported.take().assets)).toHaveLength(1);
  }finally{
   if(previous===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",previous);
  }
  expect([...picture.bytes]).toEqual([...source]);
  close(job,w);conserved(w);
 });
}
