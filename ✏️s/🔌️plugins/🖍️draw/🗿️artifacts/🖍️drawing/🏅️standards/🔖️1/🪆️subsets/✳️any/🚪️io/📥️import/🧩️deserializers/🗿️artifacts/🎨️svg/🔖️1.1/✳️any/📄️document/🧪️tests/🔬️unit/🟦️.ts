/** 🧪️ Editable SVG document fixtures, independent painted geometry, and cancellation. */
import {expect,test} from "bun:test";
import {DOMParser} from "@xmldom/xmldom";
import {SVGLoader} from "three/addons/loaders/SVGLoader.js";
import sharp from "sharp";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import {readFileSync} from "node:fs";
import fixture from "../🧫️fixtures/🔣️.json";
import {SvgImportJob} from "../../🟦️.ts";
import features from "../🧫️fixtures/🧰️features.json";
import {svgImportOutline} from "./🧰️features.ts";
import {svgImportNotice} from "../../📢️report/🟦️.ts";
import {svgColor,svgLength,SVG_NAMED_COLORS} from "../../🎨️style/🟦️.ts";
import {drawingArtifactFixture,drawingNumbers,svgNodesFixture} from "../../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
import {drawingTransformToMatrix} from "../../../../../../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";
import {multiply,type Matrix} from "../../../../../../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import {AssetPixelsJob} from "../../../../../../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../../../../../../../../../🧬️schema/🟦️.ts";
const decoded=(asset:DrawingImageAsset)=>{
 const job=new AssetPixelsJob(asset),stock={maximumItems:65536,maximumCopyBytes:1<<30,maximumCapacityBytes:1<<30,maximumReleaseBytes:1<<29,maximumDepth:256};
 while(!job.advance(stock).progress.done){}
 const {width,height,pixels}=job.result()!;
 return {width,height,samples:Array.from({length:width*height},(_,at)=>Array.from(pixels.subarray(at*4,at*4+4)))};
};
function withParser<T>(run:()=>T):T {const before=Reflect.get(globalThis,"DOMParser");Reflect.set(globalThis,"DOMParser",DOMParser);try{return run();}finally{if(before===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",before);}}
test("SVG native import consumes decoded attribute owners directly",()=>withParser(()=>{
  for(const row of fixture.filter(row=>row.after!==null)){
    expect(new Ajv({strict:true}).compile(schema)({source:row.source,id:"import"})).toBe(true);
    const job=new SvgImportJob(row.source,"import");while(!job.step(1).done){}
    expect(job.take()).toEqual(drawingArtifactFixture(row.after!));
    expect(new DOMParser().parseFromString(row.source,"image/svg+xml").documentElement?.localName).toBe("svg");
  }
  const native=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8");
  expect(native.includes("SvgAttributeValue")).toBe(true);
  expect(native.includes("XmlNode")).toBe(false);
}));
for(const row of fixture)test(`editable SVG document: ${row.name}`,()=>withParser(()=>{
  expect(new Ajv({strict:true}).compile(schema)({source:row.source,id:"import"})).toBe(true);
  const load=()=>{const job=new SvgImportJob(row.source,"import");while(!job.step(1).done){}return job.take();};
  if(row.after===null){expect(load).toThrow();return;}
  const document=load();expect(document).toEqual(drawingArtifactFixture(row.after));
  if(row.name!=="nested-inherited-style")return;
  const owned:string[]=[];
  function walk(layers:any[],parent:Matrix){for(const layer of layers){const matrix=multiply(parent,drawingTransformToMatrix(drawingNumbers(layer.transform)));if(layer.kind==="group")walk(layer.children,matrix);else if(layer.kind==="path")owned.push(`<path transform="matrix(${matrix.join(" ")})" d="${drawingNumbers(layer.segments).map((s:any)=>s.kind==="close"?"Z":`${s.kind==="move"?"M":"L"}${s.to.join(" ")}`).join(" ")}"/>`);}}
  walk(document.layers,[1,0,0,1,0,0]);
  const sample=(source:string)=>new SVGLoader().parse(source).paths.flatMap(p=>p.subPaths.map(s=>s.getPoints().map(p=>p.toArray())));
  expect(sample(`<svg xmlns="http://www.w3.org/2000/svg">${owned.join("")}</svg>`)).toEqual(sample(row.source));
}));
test("SVG import exposes incremental progress and cancellation without partial publication",()=>withParser(()=>{
  const job=new SvgImportJob(`<svg>${"<path d=\"M0 0L1 1\"/>".repeat(100)}</svg>`,"cancelled");
  const first=job.step(2);expect(first.done).toBe(false);expect(first.completed).toBe(2);
  expect(()=>job.take()).toThrow();job.cancel();expect(()=>job.step(2)).toThrow();expect(()=>job.take()).toThrow();
}));

for(const name of ["non-square-object-gradient","forward-gradient-reference-and-stops"])test(`SVG gradient ${name} preserves rendered colors against Sharp`,async()=>{
  const row=fixture.find(row=>row.name===name)!;
  const fill=withParser(()=>{const job=new SvgImportJob(row.source,"paint");while(!job.step(4).done){}return drawingNumbers((job.take().layers[0] as any).children[0].attributes.fill);});
  const source=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${fill.x1}" y1="${fill.y1}" x2="${fill.x2}" y2="${fill.y2}">${fill.stops.map((s:any)=>`<stop offset="${s.offset}" stop-color="rgb(${s.color.slice(0,3).map((v:number)=>v*255).join(",")})" stop-opacity="${s.color[3]}"/>`).join("")}</linearGradient></defs><rect width="100" height="50" fill="url(#g)"/></svg>`;
  const [expected,actual]=await Promise.all([row.source,source].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));
  expect(actual.length).toBe(expected.length);
  let maximum=0;for(let i=0;i<actual.length;i++)maximum=Math.max(maximum,Math.abs(actual[i]!-expected[i]!));expect(maximum).toBeLessThanOrEqual(2);
});

test("SVG gradient stops inherit currentColor from their definition ancestors",async()=>{
 const row=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️inherited-stops.json",import.meta.url),"utf8"));
 for(const [input,first] of [[row.source,row.first],[row.hrefSource,row.hrefFirst]]){
 const fill=withParser(()=>{const job=new SvgImportJob(input,"paint");while(!job.step(4).done){}return drawingNumbers((job.take().layers[0] as any).children[0].attributes.fill);});
 expect(fill.stops[0].color).toEqual(first);
 const source=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${fill.x1}" y1="${fill.y1}" x2="${fill.x2}" y2="${fill.y2}">${fill.stops.map((s:any)=>`<stop offset="${s.offset}" stop-color="rgb(${s.color.slice(0,3).map((v:number)=>Math.round(v*255)).join(",")})" stop-opacity="${s.color[3]}"/>`).join("")}</linearGradient></defs><rect width="100" height="50" fill="url(#g)"/></svg>`;
 const [expected,actual]=await Promise.all([input,source].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let maximum=0;for(let i=0;i<actual.length;i++)maximum=Math.max(maximum,Math.abs(actual[i]!-expected[i]!));expect(maximum).toBeLessThanOrEqual(2);}
});

test("SVG object gradient follows cubic bounds against Sharp",async()=>{
 const row=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️inherited-stops.json",import.meta.url),"utf8"));
 const fill=withParser(()=>{const job=new SvgImportJob(row.bezierSource,"paint");while(!job.step(4).done){}return drawingNumbers((job.take().layers[0] as any).children[0].attributes.fill);});
 const source=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><defs><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="${fill.x1}" y1="${fill.y1}" x2="${fill.x2}" y2="${fill.y2}"><stop stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient></defs><path d="${row.bezierPath}" fill="url(#g)"/></svg>`;
 const [expected,actual]=await Promise.all([row.bezierSource,source].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let maximum=0;for(let i=0;i<actual.length;i++)maximum=Math.max(maximum,Math.abs(actual[i]!-expected[i]!));expect(maximum).toBeLessThanOrEqual(2);
});

import compositeCases from "../../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🧩️compositing/🔣️.json";
import type {DrawingSvgNode} from "../../../../../../../../../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧬️schema/🟦️.ts";
import {SvgWriteJob} from "../../../../../../../../../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {bank,close as closeOwner} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
/** 🧵️ Drives the one job-driven SVG writer over caller-authored path rows under a finite stock and drains its owners. */
type SceneAssets=Record<string,{width:number;height:number;samples:number[][]}>;
function drawingSceneToSvg(nodes:readonly DrawingSvgNode[],viewBox:readonly[number,number,number,number],assets:SceneAssets):string{
  const plan:ScenePlanRead={assets:Object.entries(assets).map(([id,{width,height,samples}])=>({id,image:{width,height,pixels:new Uint8Array(samples.flat())}})),nodes:nodes.map((node,index):ScenePlanNode=>({id:node.id,sourcePath:[index],lockedAncestors:0,groups:node.groups??[],transform:node.transform as ScenePlanNode["transform"],visible:node.visible,opacity:node.opacity,blendMode:node.blendMode,content:{kind:"path",segments:node.segments as never,fillRule:node.fillRule==="evenodd"?"evenodd":"nonzero",fill:node.fill,stroke:node.stroke} as ScenePlanNode["content"]}))};
  const w=bank(),job=new SvgWriteJob(plan,{viewBox,maxOutputBytes:1<<24,maxWork:1e9});
  for(let at=0;at<1e6;at++){if(w.run(job,ledger=>job.advance(4096,ledger),4096).result.done){const pages=job.result();const text=Buffer.concat(Array.from({length:pages.length},(_,i)=>{const page=pages.at(i);if(page===undefined)throw Error("SVG page missing");return Buffer.from(page);})).toString("utf8");const moved=job.intoRetirement();closeOwner(moved.job,w);if(moved.output!==null)closeOwner(moved.output,w);return text;}}
  throw Error("SVG writer did not finish");
}
test("SVG pattern opacity survives import and export independently",async()=>{
 const row=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️pattern-opacity.json",import.meta.url),"utf8"));
 const {document,dropped}=withParser(()=>{const job=new SvgImportJob(row.source,"opacity");while(!job.step(8).done){}const dropped=job.dropped();return{document:job.take(),dropped}});expect(dropped).toEqual({});
 const nodes:DrawingSvgNode[]=[];function walk(layers:any[],parent:Matrix,groups:NonNullable<DrawingSvgNode["groups"]>){for(const layer of layers){const transform=multiply(parent,drawingTransformToMatrix(drawingNumbers(layer.transform)));if(layer.kind==="group"){const opacity=drawingNumbers(layer.opacity);walk(layer.children,transform,opacity!==1||layer.blendMode!=="normal"||layer.isolation?[...groups,{id:layer.id,opacity,blendMode:layer.blendMode}]:groups);}else nodes.push({id:layer.id,transform,groups,visible:layer.visible,opacity:drawingNumbers(layer.opacity),blendMode:layer.blendMode,segments:drawingNumbers(layer.segments),...drawingNumbers(layer.attributes)});}}walk(document.layers as any[],[1,0,0,1,0,0],[]);
 expect((nodes[0]!.fill as any).opacity).toBe(row.authored.fillOpacity);expect((nodes[0]!.stroke!.paint as any).opacity).toBe(row.authored.strokeOpacity);expect((nodes[0]!.fill as any).asset).toBe((nodes[0]!.stroke!.paint as any).asset);
 const assets=Object.fromEntries(Object.entries(document.assets).map(([id,asset])=>[id,decoded(asset as DrawingImageAsset)])) as SceneAssets;const output=drawingSceneToSvg(nodes,[0,0,...row.size],assets);const [expected,actual]=await Promise.all([row.source,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let maximum=0;for(let i=0;i<actual.length;i++)maximum=Math.max(maximum,Math.abs(actual[i]!-expected[i]!));expect(maximum).toBeLessThanOrEqual(2);
 for(const value of [0,1]){const source=row.source.replace('fill-opacity="0.25"',`fill-opacity="${value}"`).replace('stroke-opacity="0.75"',`stroke-opacity="${value}"`);const input=withParser(()=>{const job=new SvgImportJob(source,"edge");while(!job.step(8).done){}return job.take()});const group=(input.layers[0] as any).children[0],node=group.kind==="group"?group.children[0]:group;const attributes=drawingNumbers(node.attributes) as any;expect(attributes.fill.opacity??1).toBe(value);expect(attributes.stroke.paint.opacity??1).toBe(value);}
});
for(const row of compositeCases)test(`SVG isolated blend roundtrip: ${row.name}`,async()=>{
  const source=drawingSceneToSvg(svgNodesFixture(row.nodes),[0,0,24,16],{});
  const document=withParser(()=>{const job=new SvgImportJob(source,"roundtrip");while(!job.step(3).done){}return job.take();});
  const nodes:DrawingSvgNode[]=[];
  function walk(layers:any[],parent:Matrix,groups:NonNullable<DrawingSvgNode["groups"]>){
    for(const layer of layers){
      const matrix=multiply(parent,drawingTransformToMatrix(drawingNumbers(layer.transform)));
      if(layer.kind==="group") walk(layer.children,matrix,layer.isolation||drawingNumbers(layer.opacity)!==1||layer.blendMode!=="normal"?[...groups,{id:layer.id,opacity:drawingNumbers(layer.opacity),blendMode:layer.blendMode}]:groups);
      else nodes.push({id:layer.id,transform:matrix,groups,visible:layer.visible,opacity:drawingNumbers(layer.opacity),blendMode:layer.blendMode,segments:drawingNumbers(layer.segments),...drawingNumbers(layer.attributes)});
    }
  }
  walk(document.layers,[1,0,0,1,0,0],[]);
  const output=drawingSceneToSvg(nodes,[0,0,24,16],{});
  const [actual,expected]=await Promise.all([output,`<svg xmlns="http://www.w3.org/2000/svg" width="24" height="16">${row.svg}</svg>`].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));
  expect(actual.length).toBe(expected.length);
  let maximum=0;for(let i=0;i<actual.length;i++)maximum=Math.max(maximum,Math.abs(actual[i]!-expected[i]!));
  expect(maximum,row.name).toBeLessThanOrEqual(2);
});

const imported=(source:string)=>withParser(()=>{const job=new SvgImportJob(source,"import");while(!job.step(7).done){}const dropped=job.dropped();return {dropped,document:job.take()};});
for(const row of features)test(`SVG feature: ${row.name}`,async()=>{
  if(row.outline===null){expect(()=>imported(row.source)).toThrow();return;}
  const {document,dropped}=imported(row.source);
  expect(svgImportOutline(document.layers as any[])).toEqual(row.outline);
  expect(dropped).toEqual(row.dropped as any);
  if(row.samples)expect(Object.values(document.assets).map((asset:any)=>decoded(asset).samples)).toEqual([row.samples] as any);
  if(!row.raster)return;
  const root=new DOMParser().parseFromString(row.source,"image/svg+xml").documentElement!;
  const size=["width","height"].map(key=>{const source=root.getAttribute(key);return source===null||source.endsWith("%")?source!:String(svgLength(source,0));}),paths:string[]=[];
  const walk=(layers:any[],parent:Matrix)=>{for(const layer of layers){
    const matrix=multiply(parent,drawingTransformToMatrix(drawingNumbers(layer.transform)));
    if(layer.kind==="group"){walk(layer.children.filter((child:any)=>child.id!==`${layer.id}.viewport`),matrix);continue;}
    const {attributes,segments}=drawingNumbers(layer) as any,paint=(color:number[])=>`rgb(${color.slice(0,3).map(v=>Math.round(v*255)).join(",")})`;
    paths.push(`<path transform="matrix(${matrix.join(" ")})" d="${segments.map((s:any)=>s.kind==="close"?"Z":`${s.kind==="move"?"M":"L"}${s.to.join(" ")}`).join(" ")}" fill="${attributes.fill?paint(attributes.fill.color):"none"}"${attributes.stroke?` stroke="${paint(attributes.stroke.color)}" stroke-opacity="${attributes.stroke.color[3]}" stroke-width="${attributes.stroke.width}"`:""}/>`);
  }};
  walk(document.layers as any[],[1,0,0,1,0,0]);
  const own=`<svg xmlns="http://www.w3.org/2000/svg" width="${size[0]}" height="${size[1]}">${paths.join("")}</svg>`;
  const [expected,actual]=await Promise.all([row.source,own].map(svg=>sharp(Buffer.from(svg)).resize(96,96,{fit:"fill"}).ensureAlpha().raw().toBuffer()));
  let different=0;for(let i=0;i<actual!.length;i++)if(Math.abs(actual![i]!-expected![i]!)>8)different++;
  expect(different/actual!.length).toBeLessThan(0.002);
});
for(const row of features.filter(row=>row.roundTrip))test(`SVG paint survives export and import: ${row.name}`,()=>{
  const paints=(source:string)=>{const nodes:DrawingSvgNode[]=[],{document}=imported(source);
    const walk=(layers:any[])=>{for(const layer of layers)if(layer.kind==="group")walk(layer.children);else nodes.push({id:layer.id,transform:drawingTransformToMatrix(drawingNumbers(layer.transform)),groups:[],visible:layer.visible,opacity:drawingNumbers(layer.opacity),blendMode:layer.blendMode,segments:drawingNumbers(layer.segments),...drawingNumbers(layer.attributes)});};
    walk(document.layers as any[]);
    return {nodes,assets:Object.fromEntries(Object.entries(document.assets).map(([id,asset])=>[id,decoded(asset as DrawingImageAsset)])) as SceneAssets};
  };
  const settled=({nodes,assets}:ReturnType<typeof paints>)=>nodes.map(({fill,stroke})=>JSON.parse(JSON.stringify({fill,stroke},(key,value)=>key==="asset"?assets[value as string]:value)));
  const first=paints(row.source),again=paints(drawingSceneToSvg(first.nodes,[0,0,20,20],first.assets));
  expect(settled(again)).toEqual(settled(first));
});
test("SVG colour table and colour functions match the librsvg renderer",async()=>{
  const colors=[...SVG_NAMED_COLORS.keys(),"hsl(0,100%,50%)","hsl(210,40%,60%)","hsl(300,25%,10%)","rgb(10%,20%,30%)","#abc","#abcdef"];
  const source=`<svg xmlns="http://www.w3.org/2000/svg" width="${colors.length}" height="1" shape-rendering="crispEdges">${colors.map((color,index)=>`<rect x="${index}" width="1" height="1" fill="${color}"/>`).join("")}</svg>`;
  const pixels=await sharp(Buffer.from(source)).ensureAlpha().raw().toBuffer();
  expect(colors.length).toBe(154);
  colors.forEach((color,index)=>svgColor(color)!.slice(0,3).forEach((value,channel)=>expect(Math.abs(value*255-pixels[index*4+channel]!),color).toBeLessThanOrEqual(1)));
});
test("SVG import notice counts every dropped kind in English and German",()=>{
  const dropped={"clip-path":1};
  expect(svgImportNotice(dropped,"en")).toBe("Not imported from the SVG: clipping paths ×1.");
  expect(svgImportNotice(dropped,"de")).toBe("Nicht aus dem SVG übernommen: Beschneidungspfade ×1.");
  expect(svgImportNotice({},"en")).toBe("");
});


test("SVG image slice keeps the viewport and source crop against Sharp",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🖼️slice.json",import.meta.url),"utf8"));
 for(const row of rows){
  const {document,dropped}=withParser(()=>{const job=new SvgImportJob(row.source,"slice");while(!job.step(4).done){}const dropped=job.dropped();return {document:job.take(),dropped};});
  const group=document.layers[0] as any,image=group.children[0];
  expect(image.kind).toBe("image");expect(drawingNumbers(image.crop)).toEqual({x:row.crop[0],y:row.crop[1],width:row.crop[2],height:row.crop[3]});
  expect(drawingNumbers([image.width,image.height])).toEqual(row.frame.slice(2));
  const transform=drawingTransformToMatrix(drawingNumbers(image.transform));expect(transform).toEqual([1,0,0,1,row.frame[0],row.frame[1]]);
  expect(dropped["clip-path"]??0).toBe(0);
  const [x,y,width,height]=row.frame,[cx,cy,cw,ch]=row.crop,[sw,sh]=row.natural;
  const projected=`<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><svg x="${x}" y="${y}" width="${width}" height="${height}" viewBox="${cx} ${cy} ${cw} ${ch}" preserveAspectRatio="none"><image width="${sw}" height="${sh}" preserveAspectRatio="none" href="data:image/png;base64,${row.data}"/></svg></svg>`;
  const [expected,actual]=await Promise.all([row.source,projected].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));
  expect(actual).toEqual(expected);
 }
});

test("SVG HSL angle units agree with Sharp",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️hue.json",import.meta.url),"utf8"));
 for(const row of rows){const actual=svgColor(row.color);expect(actual,row.color).toBeDefined();actual!.forEach((value,index)=>expect(Math.abs(value-row.rgba[index]),row.color).toBeLessThan(1e-12));
 const source=`<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><rect width="1" height="1" fill="${row.color}"/></svg>`;const imported=withParser(()=>{const job=new SvgImportJob(source,"hue");while(!job.step(4).done){}const dropped=job.dropped(),document=job.take();return{dropped,fill:drawingNumbers((document.layers[0] as any).children[0].attributes.fill) as any};});expect(imported.dropped).toEqual({});expect(imported.fill.kind).toBe("solid");imported.fill.color.forEach((value:number,index:number)=>expect(Math.abs(value-row.rgba[index])).toBeLessThan(1e-12));const pixel=await sharp(Buffer.from(source)).ensureAlpha().raw().toBuffer();actual!.forEach((value,index)=>expect(Math.abs(value*255-pixel[index]!),row.color).toBeLessThanOrEqual(1));}
});

test("SVG CSS-wide paint keywords agree with Sharp",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️wide.json",import.meta.url),"utf8"));
 for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><g fill="red" fill-opacity="0.5"><rect width="1" height="1" style="${row.declaration}"/></g></svg>`;const {fill,dropped}=withParser(()=>{const job=new SvgImportJob(source,"wide");while(!job.step(4).done){}const dropped=job.dropped(),document=job.take();let node:any=document.layers[0];while(node.kind==="group")node=node.children[0];return{fill:drawingNumbers(node.attributes.fill) as any,dropped};});expect(dropped).toEqual({});expect(fill.kind).toBe("solid");expect(fill.color).toEqual(row.rgba);const [r,g,b,a]=row.rgba,reference=`<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><rect width="1" height="1" fill="rgb(${r*255},${g*255},${b*255})" fill-opacity="${a}"/></svg>`;const pixel=await sharp(Buffer.from(reference)).ensureAlpha().raw().toBuffer();fill.color.forEach((value:number,index:number)=>expect(Math.abs(value*255-pixel[index]!)).toBeLessThanOrEqual(1));}
});

test("SVG gradient stop CSS-wide keywords preserve painted colors",async()=>{
 const row=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️stop-wide.json",import.meta.url),"utf8"));
 const {fill,segments,dropped}=withParser(()=>{const job=new SvgImportJob(row.source,"wide-stop");while(!job.step(4).done){}const dropped=job.dropped(),document=job.take();const node=(document.layers[0] as any).children[0];return{fill:drawingNumbers(node.attributes.fill) as any,segments:drawingNumbers(node.segments),dropped};});expect(dropped).toEqual({});expect(fill.stops).toEqual(row.stops);
 const exported=drawingSceneToSvg([{id:"gradient",transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",fillRule:"nonzero",segments,fill} as any],[0,0,100,20],{});
 const reference=row.source.replace("stop-color:inherit;stop-opacity:inherit","stop-color:red;stop-opacity:0.5").replace("stop-color:unset;stop-opacity:initial","stop-color:black;stop-opacity:1");const [a,b]=await Promise.all([reference,exported].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let maximum=0;for(let i=0;i<a.length;i++)maximum=Math.max(maximum,Math.abs(a[i]!-b[i]!));expect(maximum).toBeLessThanOrEqual(2);
});

test("nested SVG slice preserves the viewport clip",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🪟️viewport.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><svg id="window" x="10" y="10" width="20" height="20" viewBox="0 0 20 10" preserveAspectRatio="xMidYMid slice" ${row.extra}><rect width="20" height="10" fill="red"/></svg></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"window");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],group:any;while(nodes.length){const node=nodes.pop();if(node.name==="window"){group=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(group).toBeDefined();const mask=group.attributes.compositing?.mask;expect(!!mask).toBe(row.clip);if(row.clip){expect(mask.mode).toBe("clip");const points=drawingNumbers(group.children[0].segments).filter((s:any)=>s.to).map((s:any)=>s.to);expect(points).toEqual([[5,0],[15,0],[15,10],[5,10]]);}const pixels=await sharp(Buffer.from(source)).ensureAlpha().raw().toBuffer();if(row.clip)expect(pixels[(20*40+5)*4+3]).toBe(0);expect(pixels[(20*40+20)*4+3]).toBe(255);}
});

import {DocumentSceneJob} from "../../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import {stock,drain} from "../../../../../../../../../../🧬️schema/🎬️scene/🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
test("nested viewport is clipped in the prepared scene and SVG export",async()=>{
 const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><g transform="translate(2 3) rotate(15 20 20)"><svg x="10" y="10" width="20" height="20" viewBox="0 0 20 10" preserveAspectRatio="xMidYMid slice"><rect width="20" height="10" fill="red"/></svg></g></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"clip");while(!job.step(4).done){}return job.take();});
 const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:10000},1e9);while(!scene.advance(4096,stock(4096)).done){}const plan=scene.result(),writer=new SvgWriteJob(plan,{viewBox:[0,0,40,40],maxOutputBytes:1<<24,maxWork:1e9}),w=bank();while(!w.run(writer,ledger=>writer.advance(4096,ledger),4096).result.done){}const pages=writer.result(),output=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))).toString("utf8");const [a,b]=await Promise.all([source,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let count=0,total=0;for(let i=0;i<a.length;i++){const d=Math.abs(a[i]!-b[i]!);if(d>8)count++;total+=d;}expect(count/a.length).toBeLessThan(0.01);expect(total/a.length).toBeLessThan(1);const retired=writer.intoRetirement();closeOwner(retired.job,w);if(retired.output)closeOwner(retired.output,w);const sceneRetired=scene.intoRetirement();drain(sceneRetired.job);if(sceneRetired.output)drain(scene.retireOutput(sceneRetired.output));
});

test("visible overflow image viewport is not folded into a crop",()=>{
 const image=JSON.parse(readFileSync(new URL("../🧫️fixtures/🖼️slice.json",import.meta.url),"utf8"))[0];const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><svg id="window" x="10" y="10" width="20" height="20" viewBox="1 0 2 2" preserveAspectRatio="none" overflow="visible"><image width="4" height="2" preserveAspectRatio="none" href="data:image/png;base64,${image.data}"/></svg></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"visible");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],window:any;while(nodes.length){const node=nodes.pop();if(node.name==="window"){window=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(window.kind).toBe("group");expect(window.attributes.compositing?.mask).toBeUndefined();expect(window.children[0].kind).toBe("image");
});

test("cropped image viewport keeps image presentation and matches SVG",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🖼️crop-style.json",import.meta.url),"utf8")),image=JSON.parse(readFileSync(new URL("../🧫️fixtures/🖼️slice.json",import.meta.url),"utf8"))[0];for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40">${row.style}<g ${row.visibility}><svg id="window" x="10" y="10" width="20" height="20" viewBox="1 0 2 2" preserveAspectRatio="none"><image width="${row.size??4}" height="2" preserveAspectRatio="none" href="data:image/png;base64,${image.data}" ${row.image}/></svg></g></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"crop-style");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],window:any;while(nodes.length){const node=nodes.pop();if(node.name==="window"){window=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(window.kind,row.name).toBe(row.folded?"image":"group");const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:1<<20},1e9);while(!scene.advance(4096,stock(4096)).done){}const writer=new SvgWriteJob(scene.result(),{viewBox:[0,0,40,40],maxOutputBytes:1<<24,maxWork:1e9}),w=bank();while(!w.run(writer,ledger=>writer.advance(4096,ledger),4096).result.done){}const pages=writer.result(),output=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))).toString("utf8");const [a,b]=await Promise.all([source,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let total=0;for(let i=0;i<a.length;i++)total+=Math.abs(a[i]!-b[i]!);expect(total/a.length,row.name).toBeLessThan(1);const retired=writer.intoRetirement();closeOwner(retired.job,w);if(retired.output)closeOwner(retired.output,w);const sceneRetired=scene.intoRetirement();drain(sceneRetired.job);if(sceneRetired.output)drain(scene.retireOutput(sceneRetired.output));}
});

test("nested viewport inherits the parent computed overflow",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🪟️inherit.json",import.meta.url),"utf8"));for(const row of rows){const source=row.symbol?`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><symbol id="window" viewBox="0 0 20 10" preserveAspectRatio="xMidYMid slice" ${row.extra}><rect width="20" height="10" fill="red"/></symbol></defs><use href="#window" x="10" y="10" width="20" height="20" ${row.use}/></svg>`:`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40">${row.open}<svg id="window" x="10" y="10" width="20" height="20" viewBox="0 0 20 10" preserveAspectRatio="xMidYMid slice" overflow="inherit"><rect width="20" height="10" fill="red"/></svg>${row.close}</svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"inherit-overflow");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],window:any;while(nodes.length){const node=nodes.pop();if(node.name==="window"){window=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(!!window.attributes.compositing?.mask,row.name).toBe(row.clip);const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:1<<20},1e9);while(!scene.advance(4096,stock(4096)).done){}const writer=new SvgWriteJob(scene.result(),{viewBox:[0,0,40,40],maxOutputBytes:1<<24,maxWork:1e9}),w=bank();while(!w.run(writer,ledger=>writer.advance(4096,ledger),4096).result.done){}const pages=writer.result(),output=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))).toString("utf8"),reference=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect x="${row.clip?10:0}" y="10" width="${row.clip?20:40}" height="20" fill="red"/></svg>`;const [a,b]=await Promise.all([reference,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);const retired=writer.intoRetirement();closeOwner(retired.job,w);if(retired.output)closeOwner(retired.output,w);const sceneRetired=scene.intoRetirement();drain(sceneRetired.job);if(sceneRetired.output)drain(scene.retireOutput(sceneRetired.output));}
});

test("SVG text inherits XML whitespace mode",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️space.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="200" height="30" ${row.root}><g ${row.group}><text x="0" y="20" font-family="monospace" font-size="16">${row.text}</text></g></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"spaces");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],text:any;while(nodes.length){const node=nodes.pop();if(node.kind==="text"){text=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(text.content,row.name).toBe(row.expected);const explicit=`<svg xmlns="http://www.w3.org/2000/svg" width="200" height="30"><text x="0" y="20" font-family="monospace" font-size="16" xml:space="${row.preserve?"preserve":"default"}">${row.text}</text></svg>`;const [a,b]=await Promise.all([source,explicit].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("SVG tspan relative positions use the span font size",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️span-units.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="60"><text font-family="monospace" font-size="${row.rootSize}">${row.outer?`<tspan ${row.outer}>`:""}<tspan ${row.span}>Hi</tspan>${row.outer?"</tspan>":""}</text></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"span-units");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],text:any;while(nodes.length){const node=nodes.pop();if(node.kind==="text"){text=drawingNumbers(node);break;}if(node.kind==="group")nodes.push(...node.children);}expect([text.x,text.y,text.size],row.name).toEqual([row.x,row.baseline-row.size,row.size]);const reference=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="60"><text font-family="monospace" font-size="${row.size}" x="${row.x}" y="${row.baseline}">Hi</text></svg>`;const [a,b]=await Promise.all([source,reference].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let differing=0;for(let i=0;i<a.length;i++)if(Math.abs(a[i]!-b[i]!)>8)differing++;expect(differing/a.length,row.name).toBeLessThan(0.002);}
});

test("positioned SVG spans retain their XML whitespace modes",async()=>{
 const row=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️span-space.json",import.meta.url),"utf8"));const wrap=(body:string)=>`<svg xmlns="http://www.w3.org/2000/svg" width="200" height="60">${body}</svg>`,source=wrap(`<text font-family="monospace" font-size="16">${row.spans.map((s:any)=>`<tspan x="${s.x}" y="${s.y}" xml:space="${s.space}">${s.text}</tspan>`).join("")}</text>`),reference=wrap(row.spans.map((s:any)=>`<text x="${s.x}" y="${s.y}" font-family="monospace" font-size="16" xml:space="preserve">${s.expected}</text>`).join(""));const document=withParser(()=>{const job=new SvgImportJob(source,"span-space");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],texts:any[]=[];while(nodes.length){const node=nodes.shift();if(node.kind==="text")texts.push(node);else if(node.kind==="group")nodes.unshift(...node.children);}expect(texts.map(node=>node.content)).toEqual(row.spans.map((s:any)=>s.expected));const [a,b]=await Promise.all([source,reference].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b)).toBe(true);
});

test("SVG text path normalizes its inherited whitespace mode",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️path-space.json",import.meta.url),"utf8"));for(const row of rows){const wrap=(body:string,root="")=>`<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" ${root}><defs><path id="p" d="M0 25 H200"/></defs><text font-family="monospace" font-size="16">${body}</text></svg>`,source=wrap(`<textPath href="#p" ${row.span}>${row.text}</textPath>`,row.root),reference=wrap(`<textPath href="#p" xml:space="preserve">${row.expected}</textPath>`);const document=withParser(()=>{const job=new SvgImportJob(source,"path-space");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],text:any;while(nodes.length){const node=nodes.pop();if(node.kind==="text"){text=node;break;}if(node.kind==="group")nodes.push(...node.children);}expect(text.content,row.name).toBe(row.expected);expect(text.path).toBeDefined();const [a,b]=await Promise.all([source,reference].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("SVG tspan inherits computed letter spacing",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️spacing.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="120" height="50"><text font-family="monospace" font-size="${row.parentSize}" letter-spacing="${row.parentSpacing}"><tspan font-size="${row.childSize}" x="10" y="30" ${row.childSpacing?`letter-spacing="${row.childSpacing}"`:""}>AB</tspan></text></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"spacing");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],text:any;while(nodes.length){const node=nodes.pop();if(node.kind==="text"){text=drawingNumbers(node);break;}if(node.kind==="group")nodes.push(...node.children);}const spacing=text.typography?.letterSpacing??0;expect(spacing,row.name).toBe(row.expected);const explicit=(n:number)=>`<svg xmlns="http://www.w3.org/2000/svg" width="120" height="50"><text font-family="monospace" font-size="${row.childSize}" x="10" y="30" letter-spacing="${n}">AB</text></svg>`;const [a,b]=await Promise.all([spacing,row.expected].map(n=>sharp(Buffer.from(explicit(n))).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("unpositioned SVG spans retain mixed whitespace modes in one run",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️mixed-space.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="300" height="30"><text x="0" y="20" font-family="monospace" font-size="16" ${row.root}>${row.body}</text></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source,"mixed-space");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],texts:any[]=[];while(nodes.length){const node=nodes.pop();if(node.kind==="text")texts.push(node);else if(node.kind==="group")nodes.push(...node.children);}expect(texts.length,row.name).toBe(1);expect(texts[0].content,row.name).toBe(row.expected);const explicit=(text:string)=>`<svg xmlns="http://www.w3.org/2000/svg" width="300" height="30"><text x="0" y="20" font-family="monospace" font-size="16" xml:space="preserve">${text}</text></svg>`;const [a,b]=await Promise.all([texts[0].content,row.expected].map(text=>sharp(Buffer.from(explicit(text))).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("SVG text and spans preserve CSS whitespace modes",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️css-space.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="300" height="30">${row.defs}<text x="0" y="20" font-family="monospace" font-size="16" ${row.root}>${row.body}</text></svg>`;const {document,dropped}=withParser(()=>{const job=new SvgImportJob(source,"css-space");while(!job.step(4).done){}const dropped=job.dropped();return{document:job.take(),dropped};});let nodes:any[]=[...document.layers],texts:any[]=[];while(nodes.length){const node=nodes.pop();if(node.kind==="text")texts.push(node);else if(node.kind==="group")nodes.push(...node.children);}expect(texts.length,row.name).toBe(1);expect(texts[0].content,row.name).toBe(row.expected);expect(dropped["text-formatting"]??0,row.name).toBe(0);const explicit=(text:string)=>`<svg xmlns="http://www.w3.org/2000/svg" width="300" height="30"><text x="0" y="20" font-family="monospace" font-size="16" xml:space="preserve">${text}</text></svg>`;const [a,b]=await Promise.all([texts[0].content,row.expected].map(text=>sharp(Buffer.from(explicit(text))).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("SVG paint server function names are ASCII case insensitive",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️url-case.json",import.meta.url),"utf8"));let reference:any;for(const row of rows){const source=(value:string)=>`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><defs><linearGradient id="paint" gradientUnits="userSpaceOnUse" x2="40"><stop stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient></defs><rect x="2" y="2" width="36" height="16" fill="none" stroke-width="4" style="${row.property}:${value}"/></svg>`;const document=withParser(()=>{const job=new SvgImportJob(source(row.value),"url-case");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],path:any;while(nodes.length){const node=nodes.pop();if(node.kind==="path")path=node;else if(node.kind==="group")nodes.push(...node.children);}const paint=row.property==="fill"?path.attributes.fill:path.attributes.stroke?.paint;expect(paint?.kind,row.name).toBe("linearGradient");reference??=drawingNumbers(paint);expect(drawingNumbers(paint),row.name).toEqual(reference);const [a,b]=await Promise.all([source(row.value),source("url(#paint)")].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}
});

test("SVG image pattern tile opacity composes with paint opacity",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️pattern-tile-opacity.json",import.meta.url),"utf8"));for(const row of fixture.rows){const image=(opacity:number)=>`<image width="4" height="4" preserveAspectRatio="none" opacity="${opacity}" href="${fixture.image}"/>`;const wrap=(reference:boolean)=>{const child=row.kind==="direct"?image(reference?1:row.imageOpacity):`<use href="#tileImage" opacity="${reference?1:row.useOpacity}"/>`;return `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><defs><g id="unused"/><image id="tileImage" width="4" height="4" preserveAspectRatio="none" opacity="${reference?1:row.imageOpacity}" href="${fixture.image}"/><pattern id="tile" patternUnits="userSpaceOnUse" width="4" height="4">${child}</pattern></defs><rect x="2" y="2" width="12" height="12" ${row.property==="stroke"?'fill="none"':""} stroke-width="4" ${row.property}="url(#tile)" ${row.property}-opacity="${reference?row.expected:row.paintOpacity}"/></svg>`;};const source=wrap(false),document=withParser(()=>{const job=new SvgImportJob(source,"tile-opacity");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],path:any;while(nodes.length){const node=nodes.pop();if(node.kind==="path")path=node;else if(node.kind==="group")nodes.push(...node.children);}const paint=row.property==="fill"?path.attributes.fill:path.attributes.stroke?.paint;expect(paint?.kind,row.name).toBe("pattern");expect(drawingNumbers(paint).opacity??1,row.name).toBe(row.expected);const [a,b]=await Promise.all([source,wrap(true)].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let max=0;for(let i=0;i<a.length;i++)max=Math.max(max,Math.abs(a[i]!-b[i]!));expect(max,row.name).toBeLessThanOrEqual(1);}
});

test("SVG concentric focal radius preserves radial paint",async()=>{
 const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️focal-radius.json",import.meta.url),"utf8"));for(const row of rows){const wrap=(defs:string)=>`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><defs>${defs}</defs><rect width="100" height="100" fill="url(#g)"/></svg>`,source=wrap(row.definitions),document=withParser(()=>{const job=new SvgImportJob(source,"focal-radius");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],path:any;while(nodes.length){const node=nodes.pop();if(node.kind==="path")path=node;else if(node.kind==="group")nodes.push(...node.children);}const fill=drawingNumbers(path.attributes.fill);expect(fill.kind,row.name).toBe("radialGradient");for(const [i,stop] of fill.stops.entries())expect(stop.offset,row.name).toBeCloseTo(row.offsets[i],10);const explicit=`<radialGradient id="g" gradientUnits="userSpaceOnUse" cx="${fill.cx}" cy="${fill.cy}" r="${fill.r}">${fill.stops.map((stop:any)=>`<stop offset="${stop.offset}" stop-color="rgb(${stop.color.slice(0,3).map((v:number)=>Math.round(v*255)).join(",")})" stop-opacity="${stop.color[3]}"/>`).join("")}</radialGradient>`;const [a,b]=await Promise.all([source,wrap(explicit)].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let max=0;for(let i=0;i<a.length;i++)max=Math.max(max,Math.abs(a[i]!-b[i]!));expect(max,row.name).toBeLessThanOrEqual(2);}
});

test("SVG unsupported focal radius is reported",()=>{const source=`<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><defs><radialGradient id="g" fr="75%"><stop stop-color="red"/><stop offset="1" stop-color="blue"/></radialGradient></defs><rect width="100" height="100" fill="url(#g)"/></svg>`;const dropped=withParser(()=>{const job=new SvgImportJob(source,"focal-radius");while(!job.step(4).done){}return job.dropped();});expect(dropped["radial-gradient"]).toBe(1);});


test("SVG user-space mask region clips its contents",async()=>{const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/✂️mask-region.json",import.meta.url),"utf8"));for(const row of rows){const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><mask id="m" maskUnits="userSpaceOnUse" ${row.region}><rect width="40" height="40" fill="white"/></mask></defs><g ${row.transform}><rect width="40" height="40" fill="red" mask="url(#m)"/></g></svg>`,document=withParser(()=>{const job=new SvgImportJob(source,"mask-region");while(!job.step(4).done){}return job.take();});const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:1<<20},1e9);while(!scene.advance(4096,stock(4096)).done){}const writer=new SvgWriteJob(scene.result(),{viewBox:[0,0,40,40],maxOutputBytes:1<<24,maxWork:1e9}),w=bank();while(!w.run(writer,ledger=>writer.advance(4096,ledger),4096).result.done){}const pages=writer.result(),output=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))).toString("utf8");const [a,b]=await Promise.all([source,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));let total=0;for(let i=0;i<a.length;i++)total+=Math.abs(a[i]!-b[i]!);expect(total/a.length,row.name).toBeLessThan(1);const retired=writer.intoRetirement();closeOwner(retired.job,w);if(retired.output)closeOwner(retired.output,w);const sceneRetired=scene.intoRetirement();drain(sceneRetired.job);if(sceneRetired.output)drain(scene.retireOutput(sceneRetired.output));}});

test("SVG object-bounding-box mask region reports approximation",()=>{const source=`<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><defs><mask id="m" x="0" width=".5"><rect width="40" height="40" fill="white"/></mask></defs><rect width="40" height="40" mask="url(#m)"/></svg>`;const dropped=withParser(()=>{const job=new SvgImportJob(source,"mask-region");while(!job.step(4).done){}return job.dropped();});expect(dropped.mask).toBe(1);});

test("SVG image pattern preserves inherited visibility",async()=>{const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️tile-visibility.json",import.meta.url),"utf8")),fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/🌈️pattern-tile-opacity.json",import.meta.url),"utf8"));for(const row of rows){const image=(attributes:string)=>`<image width="4" height="4" preserveAspectRatio="none" href="${fixture.image}" ${attributes}/>`;const wrap=(reference:boolean)=>{const child=row.kind==="direct"?image(reference?"":row.image):`<use href="#tileImage" ${reference?"":row.use}/>`;return `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><defs ${reference?"":row.ancestor??""}><image id="tileImage" width="4" height="4" preserveAspectRatio="none" href="${fixture.image}" ${reference?"":row.image}/><pattern id="tile" patternUnits="userSpaceOnUse" width="4" height="4" ${reference?"":row.pattern}>${child}</pattern></defs><rect width="16" height="16" fill="url(#tile)" fill-opacity="${reference?row.expected:1}"/></svg>`;};const source=wrap(false),document=withParser(()=>{const job=new SvgImportJob(source,"tile-visibility");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],path:any;while(nodes.length){const node=nodes.pop();if(node.kind==="path")path=node;else if(node.kind==="group")nodes.push(...node.children);}const paint=drawingNumbers(path.attributes.fill);expect(paint?.kind,row.name).toBe("pattern");expect(paint.opacity??1,row.name).toBe(row.expected);if(row.oracle!=="chromium"){const [a,b]=await Promise.all([source,wrap(true)].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);}}});

test("SVG import resolves element namespaces independently of prefixes",async()=>{const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/🪪️namespace.json",import.meta.url),"utf8"));for(const row of rows){const document=withParser(()=>{const job=new SvgImportJob(row.source,"namespace");while(!job.step(4).done){}return job.take();});let nodes:any[]=[...document.layers],paths=0;while(nodes.length){const node=nodes.pop();if(node.kind==="path")paths++;else if(node.kind==="group")nodes.push(...node.children);}expect(paths,row.name).toBe(row.paths);const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:1<<20},1e9);while(!scene.advance(4096,stock(4096)).done){}const writer=new SvgWriteJob(scene.result(),{viewBox:[0,0,10,10],maxOutputBytes:1<<20,maxWork:1e9}),w=bank();while(!w.run(writer,ledger=>writer.advance(4096,ledger),4096).result.done){}const pages=writer.result(),output=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))).toString("utf8");const [a,b]=await Promise.all([row.reference,output].map(svg=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()));expect(a.equals(b),row.name).toBe(true);const retired=writer.intoRetirement();closeOwner(retired.job,w);if(retired.output)closeOwner(retired.output,w);const sceneRetired=scene.intoRetirement();drain(sceneRetired.job);if(sceneRetired.output)drain(scene.retireOutput(sceneRetired.output));}});

test("SVG text run visibility follows the rendered span",()=>{const rows=JSON.parse(readFileSync(new URL("../🧫️fixtures/📝️text-visibility.json",import.meta.url),"utf8"));for(const row of rows){const document=withParser(()=>{const job=new SvgImportJob(row.source,"text-visibility");while(!job.step(4).done){}return job.take();});const visible:boolean[]=[];const visit=(node:any,parent:boolean)=>{const shown=parent&&node.visible;if(node.kind==="text")visible.push(shown);else if(node.kind==="group")for(const child of node.children)visit(child,shown);};for(const node of document.layers)visit(node,true);expect(visible,row.name).toEqual(row.visible);const scene=new DocumentSceneJob(document,{maxNodes:1024,maxDepth:32,maxSegments:65536,maxReferences:32768,maxSourceBytes:1<<20},1e9);while(!scene.advance(4096,stock(4096)).done){}const plan=scene.result(),glyphs=Array.from({length:plan.nodes.length},(_,i)=>plan.nodes.at(i)!).filter(node=>node.content.kind==="glyphs"||node.content.kind==="text");expect(glyphs.filter(node=>node.visible).length,row.name).toBe(row.visible.filter(Boolean).length);const retired=scene.intoRetirement();drain(retired.job);if(retired.output)drain(scene.retireOutput(retired.output));}});
