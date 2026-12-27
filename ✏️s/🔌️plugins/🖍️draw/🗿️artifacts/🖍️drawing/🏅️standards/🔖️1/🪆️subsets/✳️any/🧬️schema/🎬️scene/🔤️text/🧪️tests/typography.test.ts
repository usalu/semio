/** 📐️ Typography layout, line offsets, retirement and the SVG round trip of the authored text job. */
import {test,expect} from "bun:test";
import opentype from "opentype.js";
import sharp from "sharp";
import {DOMParser} from "@xmldom/xmldom";
import {binary64} from "@semio-tech/framework/value/ieee754";
import {loadBuiltinFontSources} from "@semio-tech/framework/2d/text/font/catalog";
import {stock,drive,drain,owned,plain} from "../../🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {DocumentSceneJob} from "../../📋️prepare/🎟️owned/🟦️.ts";
import type {ScenePlanOwner} from "../../🗺️plan-model/🎟️owned/🟦️.ts";
import {DocumentTextJob} from "../🟦️.ts";
import {drawingFontCatalogFamily,parseDrawingFontFamily,type DrawingFontFamily} from "../../../📝️text/🔤️family/🟦️.ts";
import {canonicalTextTypography,parseDrawingTextTypography,type DrawingTextTypography} from "../../../📝️text/📐️typography/🟦️.ts";
import {lineBreakSourceUrl} from "../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/↩️line-break/🟦️.ts";
import {unicodeSourceBytes,drawingNumbers} from "../../../../🧪️tests/🧫️fixtures/🟦️.ts";
import {SvgWriteJob} from "../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts";
import {SvgImportJob} from "../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts";
import law from "../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📐️layout/🔣️.json";

const bytes=async(url:URL)=>new Uint8Array(await Bun.file(url).arrayBuffer());
const sources=(family:DrawingFontFamily)=>loadBuiltinFontSources(drawingFontCatalogFamily(family),source=>bytes(source.url));
const limits={maxNodes:32,maxDepth:16,maxSegments:65536,maxReferences:256,maxSourceBytes:1e7};
const word=(value:number)=>binary64(value);
const words=(value:unknown):any=>typeof value==="number"?word(value):Array.isArray(value)?value.map(words):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([key,item])=>[key,words(item)])):value;
function owner(content:string,family:string,typography:DrawingTextTypography):ScenePlanOwner{
 const layer={id:"t",name:"t",kind:"text",visible:true,locked:false,opacity:word(1),blendMode:"normal",transform:{x:word(0),y:word(0),scaleX:word(1),scaleY:word(1),shear:word(0),rotation:word(0)},attributes:{fillRule:"nonzero",fill:{kind:"solid",color:[word(0),word(0),word(0),word(1)]}},x:word(law.x),y:word(law.y),content,size:word(law.size),fontFamily:family,typography:words(typography)};
 const job=new DocumentSceneJob(owned({schema:"drawing.document",id:"d",layers:[layer],assets:{}}) as any,limits,1e9);drive(job);const moved=job.intoRetirement();drain(moved.job);return moved.output!;
}
async function admit(job:DocumentTextJob,family:string){job.admitFontSources(await sources(parseDrawingFontFamily(family)),unicodeSourceBytes(),await bytes(lineBreakSourceUrl));}
async function resolve(content:string,family:string,typography:DrawingTextTypography){
 const job=new DocumentTextJob(owner(content,family,typography));
 for(let turn=0;turn<1e7;turn++){if(job.needsFontSources())await admit(job,family);if(job.advance(4096,stock(4096)).done){const moved=job.intoRetirement();drain(moved.job);return moved.output!;}}
 throw Error("Text job did not complete");
}
const glyphs=(output:ScenePlanOwner)=>{const content=plain(output.borrow()).nodes[0].content;expect(content.kind).toBe("glyphs");return content;};

test("typography wraps, aligns and spaces lines like an independent font parser states",async()=>{
 const font=opentype.parse((await sources("shareTechMono")).find(source=>source.id==="latin")!.bytes.slice().buffer as ArrayBuffer),scale=law.size/font.unitsPerEm,advance=font.charToGlyph(" ").advanceWidth!*scale;
 for(const row of law.cases){
  const typography=parseDrawingTextTypography({align:row.align,lineHeight:row.lineHeight,letterSpacing:row.letterSpacing,...(row.columns===null?{}:{boxWidth:row.columns*(advance+row.letterSpacing)+0.01})});
  const content=glyphs(await resolve(row.content,law.family,typography));
  expect(content.lines.map(([start,end]:[number,number])=>row.content.slice(start,end).trimEnd()),row.name).toEqual(row.lines);
  const contour:number[]=[];for(const segment of content.segments){if(segment.kind==="close")break;contour.push(segment.to[0]);}
  const factor=row.align==="end"?1:row.align==="center"?0.5:0,width=row.lines[0]!.length*(advance+row.letterSpacing),origin=law.x+(typography.boxWidth===undefined?-width*factor:(typography.boxWidth-width)*factor);
  expect(Math.min(...contour),row.name).toBeCloseTo(origin+font.charToGlyph(row.lines[0]![0]!).getMetrics().xMin!*scale,3);
 }
},120000);

test("line offsets address the UTF-16 source of non-ASCII text",async()=>{
 for(const row of law.offsets){
  const content=glyphs(await resolve(row.content,row.family,{align:"center"}));
  expect(content.lines,row.name).toEqual(row.utf16);
  const utf8=new TextEncoder().encode(row.content);
  expect(row.utf8.map(([start,end])=>new TextDecoder().decode(utf8.slice(start,end))),row.name).toEqual(row.lines);
 }
},120000);

test("cancelling at every turn retires the paragraph, line-break and replacement owners",async()=>{
 const row=law.cases[0]!;
 for(let cut=0;cut<10000;cut++){
  const job=new DocumentTextJob(owner(row.content,law.family,{boxWidth:100}));
  let turns=0,done=false;
  while(turns<cut&&!done){if(job.needsFontSources())await admit(job,law.family);done=job.advance(4096,stock(4096)).done;turns++;}
  if(!done)job.cancel();
  const moved=job.intoRetirement();expect(moved.output!==null).toBe(done);drain(moved.job);if(moved.output)drain(job.retireOutput(moved.output));
  if(done)return;
 }
 throw Error("Text job never completed");
},600000);

test("exported text and tspans import as the same typography",async()=>{
 const before=Reflect.get(globalThis,"DOMParser");Reflect.set(globalThis,"DOMParser",DOMParser);
 try{for(const row of law.roundTrips){
  const typography=parseDrawingTextTypography(row.typography),output=await resolve(row.content,law.family,typography);
  const writer=new SvgWriteJob(output.borrow(),{viewBox:[0,0,400,400],maxOutputBytes:1e7,maxWork:1e9});drive(writer);
  const svg=new TextDecoder().decode(Buffer.concat(plain(writer.result()) as Uint8Array[]));drain(writer.intoRetirement().job);
  expect(svg,row.name).toContain("<tspan");
  const importer=new SvgImportJob(svg,"back");while(!importer.step(64).done);
  const pending:any[]=[...importer.take().layers];let text:any;
  while(pending.length){const layer=pending.pop();if(layer.kind==="text")text=layer;else if(layer.kind==="group")pending.push(...layer.children);}
  const layer=drawingNumbers(text) as any;
  expect(layer.content,row.name).toBe(row.content);
  expect(canonicalTextTypography(layer.typography??{}),row.name).toEqual(canonicalTextTypography(typography));
  expect(layer.x,row.name).toBeCloseTo(law.x,6);expect(layer.y,row.name).toBeCloseTo(law.y,6);
  expect(layer.fontFamily).toBe(law.family);
 }}finally{if(before===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",before);}
},120000);

test("a text without any glyph keeps the caret the font metrics state",async()=>{
 const font=opentype.parse((await sources("shareTechMono")).find(source=>source.id==="latin")!.bytes.slice().buffer as ArrayBuffer),scale=law.size/font.unitsPerEm;
 for(const row of law.blank){
  const content=glyphs(await resolve(row.content,"shareTechMono",{}));
  const baseline=law.y+law.size,bottom=baseline+(row.lines-1)*1.2*law.size-font.tables.hhea!.descender*scale;
  expect(content.segments,row.name).toEqual([{kind:"move",to:[law.x,baseline-font.tables.hhea!.ascender*scale]},{kind:"line",to:[law.x,bottom]},{kind:"close"}]);
 }
},120000);

test("glyphs on a circle stand where the SVG text path rule puts them, as librsvg draws the font's own outlines",async()=>{
 const row=law.circle,[cx,cy]=row.center,radius=row.radius,size=law.size,base={visible:true,locked:false,opacity:word(1),blendMode:"normal",transform:{x:word(0),y:word(0),scaleX:word(1),scaleY:word(1),shear:word(0),rotation:word(0)},attributes:{fillRule:"nonzero",fill:{kind:"solid",color:[word(0),word(0),word(0),word(1)]}}};
 const arc=(x:number)=>({kind:"arc",rx:word(radius!),ry:word(radius!),rotation:word(0),largeArc:false,sweep:true,to:[word(x),word(cy!)]});
 const font=opentype.parse((await sources("shareTechMono")).find(source=>source.id==="latin")!.bytes.slice().buffer as ArrayBuffer),glyphs=[...row.content].map(character=>font.charToGlyph(character));
 const draw=async(d:string)=>{const{data}=await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${400*row.scale}" height="${400*row.scale}" viewBox="0 0 400 400">${d}</svg>`)).ensureAlpha().raw().toBuffer({resolveWithObject:true});return Array.from({length:data.length/4},(_,at)=>data[at*4+3]!>127);};
 for(const side of["left","right"])for(const startOffset of row.offsets){
  const layers=[{...base,id:"base",name:"base",kind:"path",segments:[{kind:"move",to:[word(cx!-radius!),word(cy!)]},arc(cx!+radius!)]},{...base,id:"t",name:"t",kind:"text",x:word(0),y:word(0),content:row.content,size:word(size),fontFamily:law.family,path:{layerId:"base",startOffset:word(startOffset),side}}];
  const scene=new DocumentSceneJob(owned({schema:"drawing.document",id:"d",layers,assets:{}}) as any,limits,1e9);drive(scene);const prepared=scene.intoRetirement();drain(prepared.job);
  const job=new DocumentTextJob(prepared.output!);let output:ScenePlanOwner|null=null;
  for(let turn=0;turn<1e7&&output===null;turn++){if(job.needsFontSources())await admit(job,law.family);if(job.advance(4096,stock(4096)).done){const moved=job.intoRetirement();drain(moved.job);output=moved.output!;}}
  const ours=plain(output!.borrow()).nodes[1].content.segments.map((segment:any)=>segment.kind==="close"?"Z":`${({move:"M",line:"L",quad:"Q",cubic:"C"} as any)[segment.kind]}${[segment.ctrl,segment.ctrl1,segment.ctrl2,segment.to].filter(Boolean).flat().join(" ")}`).join("");
  const placed=(start:number)=>{let pen=0;return glyphs.map(glyph=>{
   const advance=glyph.advanceWidth!*size/font.unitsPerEm,along=start+pen+advance/2,arcAt=side==="left"?along:Math.PI*radius!-along,angle=Math.PI+arcAt/radius!,turn=angle*180/Math.PI+(side==="left"?90:270);
   pen+=advance;
   return`<path transform="translate(${cx!+radius!*Math.cos(angle)} ${cy!+radius!*Math.sin(angle)}) rotate(${turn}) translate(${-advance/2} 0)" d="${glyph.getPath(0,0,size).toPathData(6)}"/>`;
  }).join("");};
  const[drawn,expected,moved]=[await draw(`<path d="${ours}"/>`),await draw(placed(startOffset)),await draw(placed(startOffset+row.shift))];
  const ink=expected.filter(Boolean).length,differing=(other:boolean[])=>other.filter((value,at)=>value!==drawn[at]).length/ink;
  expect(ink).toBeGreaterThan(300);
  expect(differing(expected),`${side} ${startOffset}`).toBeLessThan(row.mismatch);
  expect(differing(moved),`${side} ${startOffset} moved`).toBeGreaterThan(row.mismatch*4);
 }
},60000);
test("text on a path follows its layer and survives the SVG round trip",async()=>{
 const row=law.path,base=(id:string)=>({id,name:id,visible:true,locked:false,opacity:word(1),blendMode:"normal",transform:{x:word(0),y:word(0),scaleX:word(1),scaleY:word(1),shear:word(0),rotation:word(0)},attributes:{fillRule:"nonzero",fill:{kind:"solid",color:[word(0),word(0),word(0),word(1)]}}});
 const layers=[{...base("base"),kind:"path",segments:[{kind:"move",to:row.from.map(word)},{kind:"line",to:row.to.map(word)}]},{...base("t"),kind:"text",x:word(law.x),y:word(law.y),content:row.content,size:word(law.size),fontFamily:law.family,path:{layerId:"base",startOffset:word(row.startOffset),side:"left"}}];
 const scene=new DocumentSceneJob(owned({schema:"drawing.document",id:"d",layers,assets:{}}) as any,limits,1e9);drive(scene);const prepared=scene.intoRetirement();drain(prepared.job);
 const job=new DocumentTextJob(prepared.output!);let output:ScenePlanOwner|null=null;
 for(let turn=0;turn<1e7&&output===null;turn++){if(job.needsFontSources())await admit(job,law.family);if(job.advance(4096,stock(4096)).done){const moved=job.intoRetirement();drain(moved.job);output=moved.output!;}}
 const content=plain(output!.borrow()).nodes[1].content;
 expect(content.kind).toBe("glyphs");expect(content.path.segments.length).toBe(2);
 const font=opentype.parse((await sources("shareTechMono")).find(source=>source.id==="latin")!.bytes.slice().buffer as ArrayBuffer),box=font.getPath(row.content,0,0,law.size).getBoundingBox();
 const xs:number[]=content.segments.flatMap((segment:any)=>segment.kind==="close"?[]:[segment.to[0]]),ys:number[]=content.segments.flatMap((segment:any)=>segment.kind==="close"?[]:[segment.to[1]]);
 expect(Math.min(...xs)).toBeCloseTo(row.startOffset+box.x1,3);expect(Math.max(...ys)).toBeCloseTo(row.from[1]!+box.y2,3);
 const writer=new SvgWriteJob(output!.borrow(),{viewBox:[0,0,400,400],maxOutputBytes:1e7,maxWork:1e9});drive(writer);
 const svg=new TextDecoder().decode(Buffer.concat(plain(writer.result()) as Uint8Array[]));drain(writer.intoRetirement().job);
 const parsed=new DOMParser().parseFromString(svg,"image/svg+xml"),span=parsed.getElementsByTagName("textPath")[0]!;
 expect(span.textContent).toBe(row.content);expect(span.getAttribute("startOffset")).toBe(String(row.startOffset));
 expect(parsed.getElementsByTagName("path").length).toBeGreaterThan(1);
 const before=Reflect.get(globalThis,"DOMParser");Reflect.set(globalThis,"DOMParser",DOMParser);
 try{
  const importer=new SvgImportJob(svg,"back");while(!importer.step(64).done);
  const pending:any[]=[...importer.take().layers],found:any[]=[];
  while(pending.length){const layer=pending.pop();found.push(layer);if(layer.kind==="group")pending.push(...layer.children);}
  const text=found.find(layer=>layer.kind==="text"&&layer.path);
  expect(found.some(layer=>layer.kind==="path"&&layer.id===text.path.layerId)).toBe(true);
  const layer=drawingNumbers(text) as any;
  expect(layer.content).toBe(row.content);expect(layer.path.startOffset).toBe(row.startOffset);expect(layer.path.side).toBe("left");
  expect(layer.x).toBeCloseTo(law.x,6);expect(layer.y).toBeCloseTo(law.y,6);
 }finally{if(before===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",before);}
},120000);
