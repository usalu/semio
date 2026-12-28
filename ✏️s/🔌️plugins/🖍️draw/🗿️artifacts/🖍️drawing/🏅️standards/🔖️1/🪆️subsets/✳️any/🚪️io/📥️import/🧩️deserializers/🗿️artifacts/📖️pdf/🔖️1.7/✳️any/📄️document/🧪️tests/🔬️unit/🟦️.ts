/** 🧪️ PDF page import against the shared cases; path geometry, page transforms and colours are cross-checked with PDF.js. */
import {describe,expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import {AssetPixelsJob,assetName} from "../../../../../../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../../../../../../../../../🧬️schema/🟦️.ts";
import {PdfImportJob,PDF_IMPORT_LIMITS,type PdfImportLimits} from "../../🟦️.ts";
import {PdfRefusal,type PdfArg,type PdfPageProgram} from "../../📜️program/🟦️.ts";
import {pdfImportNotice} from "../../📢️report/🟦️.ts";
import {insertionParent,planPdfInsert} from "../../📥️insert/🟦️.ts";
import {PdfBatch,PDF_BATCH_FILES,PDF_BATCH_LIMITS} from "../../📚️batch/🟦️.ts";
import {evaluate} from "../../🎨️paint/🟦️.ts";
import {drawingNumbers} from "../../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
import {parseDrawingArtifact} from "../../../../../../../../../../🧬️schema/🟦️.ts";

const rounded=(value:number):string=>String(Math.round(value*1000)/1000||0);
const list=(values:number[])=>values.map(rounded).join(" ");
function paint(fill:any):string {
  if(fill.kind==="solid")return `solid ${list(fill.color)}`;
  const stops=fill.stops.map((stop:any)=>`${rounded(stop.offset)} ${list(stop.color)}`).join("; ");
  if(fill.kind==="linearGradient")return `linear ${list([fill.x1,fill.y1,fill.x2,fill.y2])} | ${stops}`;
  return `radial ${list([fill.cx,fill.cy,fill.r])} | ${stops}`;
}
function stroke(line:any):string {
  let out=`${line.paint?paint(line.paint):`solid ${list(line.color)}`} w${rounded(line.width)} ${line.cap} ${line.join}`;
  if(line.miterLimit!==undefined)out+=` m${rounded(line.miterLimit)}`;
  if(line.dash)out+=` dash ${list(line.dash)}`;
  if(line.dashOffset!==undefined)out+=` offset ${rounded(line.dashOffset)}`;
  return out;
}
function matrixOf(t:any):[number,number,number,number,number,number] {
  const sine=Math.sin(t.rotation),cosine=Math.cos(t.rotation);
  return [cosine*t.scaleX,sine*t.scaleX,cosine*t.shear-sine*t.scaleY,sine*t.shear+cosine*t.scaleY,t.x,t.y];
}
const spot=(p:number[])=>`${rounded(p[0]!)} ${rounded(p[1]!)}`;
function pathText(segments:any[]):string {
  return segments.map(s=>s.kind==="move"?`M${spot(s.to)}`:s.kind==="line"?`L${spot(s.to)}`:s.kind==="quad"?`Q${spot(s.ctrl)} ${spot(s.to)}`:s.kind==="cubic"?`C${spot(s.ctrl1)} ${spot(s.ctrl2)} ${spot(s.to)}`:"Z").join(" ");
}
function outline(layer:any):any {
  const out:any={kind:layer.kind,id:layer.id,name:layer.name},attributes=layer.attributes;
  if(!layer.visible)out.visible=false;
  if(layer.opacity!==1)out.opacity=layer.opacity;
  if(layer.blendMode!=="normal")out.blend=layer.blendMode;
  const placed=list(matrixOf(layer.transform));
  if(placed!=="1 0 0 1 0 0")out.matrix=placed;
  if(attributes.fill)out.fill=paint(attributes.fill);
  if(attributes.stroke)out.stroke=stroke(attributes.stroke);
  if(layer.kind==="path"){out.path=pathText(layer.segments);if(attributes.fillRule==="evenodd")out.rule="evenodd";}
  if(attributes.compositing?.mask)out.mask=attributes.compositing.mask.mode;
  if(layer.kind==="image")out.image=`${layer.imageKey} ${rounded(layer.width)} ${rounded(layer.height)}`;
  if(layer.kind==="text")out.text=`${layer.content} ${rounded(layer.x)} ${rounded(layer.y)} ${rounded(layer.size)} ${layer.fontFamily}`;
  if(layer.kind==="group")out.children=layer.children.map(outline);
  return out;
}
function run(program:PdfPageProgram,limits:PdfImportLimits=PDF_IMPORT_LIMITS,budget=64){
  const job=new PdfImportJob(program,"import",limits);
  while(!job.advance(budget).done);
  return job.take();
}
const program=(value:unknown)=>value as PdfPageProgram;
const decoded=(asset:DrawingImageAsset)=>{
 const job=new AssetPixelsJob(asset),stock={maximumItems:65536,maximumCopyBytes:1<<30,maximumCapacityBytes:1<<30,maximumReleaseBytes:1<<29,maximumDepth:256};
 while(!job.advance(stock).progress.done){}
 const {width,height,pixels}=job.result()!;
 return {width,height,samples:Array.from({length:width*height},(_,at)=>Array.from(pixels.subarray(at*4,at*4+4)))};
};

describe("PDF page programs",()=>{
  const admits=new Ajv({strict:false}).compile(schema);
  for(const row of fixture.cases as any[])test(row.name,()=>{
    expect(admits(row.program)).toBe(true);
    for(const budget of [1,64]){
      const {document,report}=run(program(row.program),PDF_IMPORT_LIMITS,budget);
      expect(()=>parseDrawingArtifact(document)).not.toThrow();
      const numbers=drawingNumbers(document.layers);
      const named=Object.keys(document.assets),held=Object.values(document.assets) as DrawingImageAsset[];
      expect(named).toEqual(held.map(assetName));
      expect(numbers.map(outline)).toEqual(JSON.parse(named.reduce((text,name,at)=>text.replaceAll(`pdf.image.${at} `,`${name} `),JSON.stringify(row.layers))));
      expect<unknown>(report.dropped).toEqual(row.dropped??{});
      expect<unknown>(Object.fromEntries(held.map((asset,at)=>[`pdf.image.${at}`,decoded(asset)]))).toEqual(row.assets??{});
      if(row.artboard)expect<unknown>(drawingNumbers(document.artboard)).toEqual({width:row.artboard[0],height:row.artboard[1]});
    }
  });
  test("refusals leave no drawing",()=>{
    for(const row of fixture.refusals as any[]){
      let code="";
      try{run(program(row.program),{...PDF_IMPORT_LIMITS,layers:row.layerLimit??PDF_IMPORT_LIMITS.layers});}
      catch(error){code=(error as PdfRefusal).code;}
      expect(code).toBe(row.refusal);
    }
  });
  test("progress and cancel",()=>{
    const job=new PdfImportJob(program(fixture.cases[0]!.program),"import");
    const progress=job.advance(3);
    expect([progress.done,progress.completed,progress.pending>0]).toEqual([false,3,true]);
    job.cancel();
    expect(()=>job.advance(1)).toThrow();
    expect(()=>job.take()).toThrow();
  });
  test("notices in both languages, singular and plural",()=>{
    for(const row of fixture.notices as any[])expect<unknown>(pdfImportNotice(row.report)??null).toEqual(row.notice);
  });
});

describe("PDF page insert",()=>{
  for(const row of fixture.inserts as any[])test(row.name,()=>{
    const job=new PdfImportJob(program(row.program),"import",PDF_IMPORT_LIMITS,"pdf");
    while(!job.advance(64).done);
    const plan=planPdfInsert(job.take().document,"pdf",row.placement,row.chunk);
    expect<unknown>(plan.layers.map(({layer,...place})=>({...place,layer:outline(drawingNumbers(layer))}))).toEqual(row.layers);
    expect(plan.selected).toBe("pdf");
  });
  test("the group an insert goes into",()=>{
    for(const row of fixture.parents.rows as any[])expect<unknown>(insertionParent({layers:fixture.parents.layers} as any,row.named,row.selected)).toBe(row.parent);
  });
});
function drop(row:any){
  const batch=new PdfBatch(row.files.map((file:any)=>file.name),row.pages,{document:"import",root:"pdf",index:3,centre:[500,400]},{page:{...PDF_IMPORT_LIMITS,layers:row.layerLimit??PDF_IMPORT_LIMITS.layers},bytes:row.byteLimit??PDF_BATCH_LIMITS.bytes});
  while(!batch.done()){
    const at=batch.awaiting();
    if(at===undefined){
      const page=batch.pageAwaiting(),file=row.files[batch.current()];
      if(page===undefined)batch.advance(1);
      else batch.supply(program({...file.program,pages:file.count,page,...(file.broken?.includes(page)?{mediaBox:[0,0,0,100]}:{})}));
      continue;
    }
    const file=row.files[at];
    if(!batch.admitBytes(file.bytes??1,16_777_216))continue;
    if(file.refusal)batch.fail(file.refusal);else if(file.count)batch.choose(file.count);else batch.supply(program(file.program));
    if(row.cancelIn===at){batch.advance(1);batch.cancel();break;}
  }
  return batch;
}
describe("PDF drops of several files",()=>{
  for(const row of fixture.batches as any[])test(row.name,()=>{
    const batch=drop(row);
    if(row.cancelIn!==undefined){
      expect(batch.awaiting()).toBe(undefined);
      expect(()=>batch.take()).toThrow();
      expect(()=>batch.advance(1)).toThrow();
      return;
    }
    const result=batch.take();
    expect<unknown>(result.layers.map(({index,layer})=>({index,id:(layer as any).id,matrix:list(matrixOf(drawingNumbers((layer as any).transform)))}))).toEqual(row.layers);
    expect<unknown>(result.selected).toEqual(row.layers.map((layer:any)=>layer.id));
    expect<unknown>(result.notice??null).toEqual(row.notice);
  });
  test("a drop holds at least one and at most the maximum of files",()=>{
    for(const count of [0,PDF_BATCH_FILES+1])expect(()=>new PdfBatch(Array(count).fill("a.pdf"),false,{document:"import",root:"pdf"})).toThrow();
  });
});
/** 🌳️ `depth` levels of arrays with `fanout` children each, one output per leaf. */
const bush=(fanout:number,depth:number):any=>depth?{kind:5,functions:Array.from({length:fanout},()=>bush(fanout,depth-1))}:{kind:2,domain:[0,1],c0:[0],c1:[1],n:1};
describe("PDF hostile colour functions",()=>{
  for(const row of fixture.hostile as any[])test(row.name,()=>{
    const tint=bush(row.fanout,row.depth);
    const {document,report}=run({mediaBox:[0,0,100,100],operators:[{op:"cs",args:["spot"]},{op:"scn",args:[1]},{op:"re",args:[0,0,5,5]},{op:"f"}],resources:{colorSpaces:{spot:{family:"separation",alternate:{family:"gray"},tint}}}});
    expect(paint(drawingNumbers(document.layers)[0].attributes.fill)).toBe(row.fill);
    expect<unknown>(report.dropped).toEqual(row.dropped);
  });
});
describe("PDF page nesting",()=>{
  test("scope chains beyond the drawing's depth are cut and counted",()=>{
    const operators=Array.from({length:32},()=>[{op:"re",args:[0,0,50,50]},{op:"W"},{op:"n"}]).flat();
    const {document,report}=run({mediaBox:[0,0,100,100],operators:[...operators,{op:"re",args:[1,1,2,2]},{op:"f"}]});
    let depth=0;
    for(let layer:any=document.layers[0];layer.kind==="group";layer=layer.children[1])depth++;
    expect(depth).toBe(30);
    expect<unknown>(report.dropped).toEqual({"group-depth":2});
  });
});
const written=(value:PdfArg):string=>Array.isArray(value)?`[${value.map(written).join(" ")}]`:typeof value==="string"?`/${value}`:String(value);
/** ✍️ The smallest uncompressed PDF holding one page of the case's own operators. */
function pdfBytes(page:PdfPageProgram):Uint8Array {
  const content=page.operators.map(o=>[...(o.args??[]).map(written),o.op].join(" ")).join("\n");
  const extra=[page.cropBox?`/CropBox [${page.cropBox.join(" ")}]`:"",page.rotate?`/Rotate ${page.rotate}`:"",page.userUnit?`/UserUnit ${page.userUnit}`:""].join(" ");
  const objects=["<< /Type /Catalog /Pages 2 0 R >>","<< /Type /Pages /Kids [3 0 R] /Count 1 >>",`<< /Type /Page /Parent 2 0 R /MediaBox [${page.mediaBox!.join(" ")}] ${extra} /Resources << >> /Contents 4 0 R >>`,`<< /Length ${content.length} >>\nstream\n${content}\nendstream`];
  let out="%PDF-1.7\n";
  const offsets=objects.map((body,index)=>{const at=out.length;out+=`${index+1} 0 obj\n${body}\nendobj\n`;return at;});
  const xref=out.length;
  out+=`xref\n0 ${objects.length+1}\n0000000000 65535 f \n${offsets.map(at=>`${String(at).padStart(10,"0")} 00000 n \n`).join("")}trailer\n<< /Size ${objects.length+1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return new TextEncoder().encode(out);
}
type Painted={path:string;fill?:number[];stroke?:number[];width?:number};
/** 🔮️ The painted paths PDF.js reads from the bytes, in the y-down page it would draw. */
async function oracle(bytes:Uint8Array,number:number):Promise<Painted[]> {
  const pdfjs=await import("pdfjs-dist/legacy/build/pdf.mjs");
  const document=await pdfjs.getDocument({data:bytes,verbosity:0}).promise;
  const page=await document.getPage(number),operators=await page.getOperatorList(),OPS=pdfjs.OPS;
  const multiply=(a:number[],b:number[])=>[a[0]!*b[0]!+a[2]!*b[1]!,a[1]!*b[0]!+a[3]!*b[1]!,a[0]!*b[2]!+a[2]!*b[3]!,a[1]!*b[2]!+a[3]!*b[3]!,a[0]!*b[4]!+a[2]!*b[5]!+a[4]!,a[1]!*b[4]!+a[3]!*b[5]!+a[5]!];
  const hex=(value:string)=>[1,3,5].map(at=>parseInt(value.slice(at,at+2),16));
  let state={ctm:page.getViewport({scale:1}).transform as number[],fill:[0,0,0],stroke:[0,0,0],width:1};
  const stack:typeof state[]=[],out:Painted[]=[];
  operators.fnArray.forEach((code:number,index:number)=>{
    const args=operators.argsArray[index] as any;
    if(code===OPS.save)stack.push({...state});
    else if(code===OPS.restore)state=stack.pop()!;
    else if(code===OPS.transform)state.ctm=multiply(state.ctm,Array.from(args as ArrayLike<number>));
    else if(code===OPS.setFillRGBColor)state.fill=hex(args[0]);
    else if(code===OPS.setStrokeRGBColor)state.stroke=hex(args[0]);
    else if(code===OPS.setLineWidth)state.width=args[0];
    else if(code===OPS.constructPath&&args[0]!==OPS.endPath){
      const data=Array.from(args[1][0] as ArrayLike<number>),m=state.ctm,parts:string[]=[];
      for(let at=0;at<data.length;){
        const kind=data[at++]!,count=[1,1,3,2,0][kind]!,letter="MLCQZ"[kind]!;
        const pairs=Array.from({length:count},()=>{const x=data[at++]!,y=data[at++]!;return spot([m[0]!*x+m[2]!*y+m[4]!,m[1]!*x+m[3]!*y+m[5]!]);});
        parts.push(letter+pairs.join(" "));
      }
      if([OPS.closeStroke,OPS.closeFillStroke,OPS.closeEOFillStroke].includes(args[0])&&parts.at(-1)!=="Z")parts.push("Z");
      const fills=[OPS.fill,OPS.eoFill,OPS.fillStroke,OPS.eoFillStroke,OPS.closeFillStroke,OPS.closeEOFillStroke].includes(args[0]);
      const strokes=[OPS.stroke,OPS.closeStroke,OPS.fillStroke,OPS.eoFillStroke,OPS.closeFillStroke,OPS.closeEOFillStroke].includes(args[0]);
      out.push({path:parts.join(" "),...(fills?{fill:state.fill}:{}),...(strokes?{stroke:state.stroke,width:state.width*Math.sqrt(Math.abs(m[0]!*m[3]!-m[1]!*m[2]!))}:{})});
    }
  });
  await document.destroy();
  return out;
}
/** 🗺️ The painted path layers of an expected outline, moved to page coordinates. */
function expected(layers:any[]):any[] {
  return layers.flatMap(layer=>layer.kind==="group"?expected(layer.children):layer.kind!=="path"||layer.path==="*"||layer.name!=="path"?[]:[layer]);
}
function compare(found:Painted[],layers:any[],skipFill:string[]=[]):void {
  const wanted=expected(layers);
  expect(found.length).toBe(wanted.length);
  wanted.forEach((layer,index)=>{
    const m=(layer.matrix??"1 0 0 1 0 0").split(" ").map(Number),seen=found[index]!;
    const path=layer.path.replace(/(-?[\d.]+) (-?[\d.]+)/g,(_:string,x:string,y:string)=>spot([m[0]*Number(x)+m[2]*Number(y)+m[4],m[1]*Number(x)+m[3]*Number(y)+m[5]]));
    expect(seen.path).toBe(path);
    const near=(colour:number[],text:string)=>text.split(" ").slice(1,4).forEach((value,channel)=>expect(Math.abs(colour[channel]!-Number(value)*255)).toBeLessThanOrEqual(1));
    expect(seen.fill!==undefined).toBe(layer.fill!==undefined);
    expect(seen.stroke!==undefined).toBe(layer.stroke!==undefined);
    if(layer.fill&&!skipFill.includes(layer.id))near(seen.fill!,layer.fill);
    if(layer.stroke){near(seen.stroke!,layer.stroke);if(!layer.matrix)expect(rounded(seen.width!)).toBe(/ w([\d.]+)/.exec(layer.stroke)![1]!);}
  });
}

describe("PDF.js oracle",()=>{
  for(const row of (fixture.cases as any[]).filter(row=>row.oracle))test(row.name,async()=>{
    compare(await oracle(pdfBytes(program(row.program)),1),row.layers,row.oracleSkipFill);
  });
  test("byte fixtures",async()=>{
    for(const row of fixture.files as any[])compare(await oracle(new Uint8Array(readFileSync(new URL(`../🧫️fixtures/${row.file}`,import.meta.url))),row.page),row.layers);
  });
  test("every page rotation",async()=>{
    for(const rotate of [0,90,180,270]){
      const page:PdfPageProgram={mediaBox:[5,10,205,110],rotate,userUnit:1.5,operators:[{op:"m",args:[20,30]},{op:"l",args:[120,40]},{op:"l",args:[60,90]},{op:"f"}]};
      const {document}=run(page);
      const found=await oracle(pdfBytes(page),1);
      expect(pathText(drawingNumbers(document.layers)[0].segments)).toBe(found[0]!.path);
    }
  });
  test("exponential functions",()=>{
    expect(evaluate({kind:2,domain:[0,1],c0:[0,1],c1:[1,0],n:2},[0.5])).toEqual([0.25,0.75]);
  });
});
