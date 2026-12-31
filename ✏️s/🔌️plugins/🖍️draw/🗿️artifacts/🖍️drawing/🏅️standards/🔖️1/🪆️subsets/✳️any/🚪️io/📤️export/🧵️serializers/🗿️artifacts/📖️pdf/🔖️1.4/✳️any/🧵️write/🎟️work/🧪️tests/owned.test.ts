import inactiveMatte from "../../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/inactive-matte.json";
import rasterGeometry from "../../../../../../../🎟️work/📐️scope-geometry/🧪️tests/🧫️fixtures/🔣️.json";
import nestedShadow from "./nested-shadow-crop.json";
import arcConic from "../../../../../../🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🧫️fixtures/corrected-arc-conic.json";
import {pdfNodePixels,pdfPixels} from "../../🧪️tests/🔮️oracle/🟦️.ts";
import sharp from "sharp";
/** 📖️ Actual PDF owners retain every original scene and private byte body through finite grants and failures. */
import {test,expect,spyOn} from "bun:test";
import Ajv from "ajv";
import {PdfWriteJob,type PdfWriteLimits} from "../../🟦️.ts";
import law from "../📐️.json";
import schema from "../🔣️.json";
import {RetainedWorkLedger,RetainedWorkBuffer,type RetainedWorkTurn} from "../../../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {bank,close,conserved,finish as finishRetirement,projection} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
const limits:PdfWriteLimits={viewBox:[0,0,2,1],maxOutputBytes:65536,maxWork:1e9},zero={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
export const input=():ScenePlanRead=>({assets:[],nodes:[{id:"original",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[2,0]},{kind:"line",to:[2,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null}}] satisfies ScenePlanNode[]});
export function finish(job:PdfWriteJob,w:ReturnType<typeof bank>,quantum=1){let done=false,work=0;for(let at=0;!done&&at<1e6;at++){const p=w.run(job,ledger=>job.advance(quantum,ledger),quantum).result;expect(p.work-work).toBeGreaterThanOrEqual(0);expect(p.work-work).toBeLessThanOrEqual(quantum);work=p.work;done=p.done;}expect(done).toBe(true);return work;}
export function retire(job:PdfWriteJob,w:ReturnType<typeof bank>){const moved=job.intoRetirement();close(moved.job,w);if(moved.output!==null)close(moved.output,w);conserved(w);return moved.output!==null;}
test("original PDF contract and zero-authority turn cannot advance even the initial object table",()=>{expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);const source=input(),before=projection(source),job=new PdfWriteJob(source,limits),work=new RetainedWorkLedger({maximumItems:0,maximumCopyBytes:0,maximumCapacityBytes:0,maximumReleaseBytes:0,maximumDepth:0}),progress=Reflect.apply(PdfWriteJob.prototype.advance,job,[1,work]);expect(progress.work).toBe(0);expect(work.receipt).toEqual(zero);expect(job.lastTurnWork()).toBe(0);job.cancel();retire(job,bank());expect(projection(source)).toBe(before);});
test("actual PDF object body and output demands refuse each positive axis without changed bytes or renewed stock",()=>{const source=input(),before=projection(source),job=new PdfWriteJob(source,limits),w=bank(),seen=new Set<string>();let done=false;for(let at=0;!done&&at<1e6;at++){const d=job.nextWorkDemand();if(!seen.has("capacity")&&d.capacityBytes===0){w.run(job,ledger=>job.advance(1,ledger),1,{maximumCapacityBytes:0});continue;}for(const[axis,key,value]of[["items","maximumItems",1],["copy","maximumCopyBytes",d.copyBytes],["capacity","maximumCapacityBytes",d.capacityBytes],["depth","maximumDepth",d.depth]]as const){if(value===0||seen.has(axis))continue;for(let repeat=0;repeat<3;repeat++){const denied=w.run(job,ledger=>job.advance(1,ledger),1,{[key]:value-1});expect(denied.cpu).toBe(0);expect(denied.work.receipt).toEqual(zero);}seen.add(axis);}done=w.run(job,ledger=>job.advance(1,ledger)).result.done;}expect(done).toBe(true);const moved=job.intoRetirement();close(moved.job,w);if(moved.output===null)throw Error("Actual PDF output missing");const output=moved.output;for(let at=0;!output.terminalIsEmpty()&&at<1e6;at++){const d=output.nextDemand();if(!seen.has("release")&&d.releaseBytes===0){w.run(output,ledger=>output.advance(1,ledger),1,{maximumReleaseBytes:0});continue;}if(d.releaseBytes>0&&!seen.has("release")){for(let repeat=0;repeat<3;repeat++){const denied=w.run(output,ledger=>output.advance(1,ledger),1,{maximumReleaseBytes:d.releaseBytes-1});expect(denied.cpu).toBe(0);expect(denied.work.receipt).toEqual(zero);}seen.add("release");}w.run(output,ledger=>output.advance(1,ledger));}expect([...seen].sort()).toEqual([...law.deniedAxes].sort());conserved(w);expect(projection(source)).toBe(before);});
test("a real failing PDF table write preserves its exact cause current CPU and every partial body",()=>{const w=bank(),source=input(),before=projection(source),job=new PdfWriteJob(source,limits),cause=Error("Actual PDF table posting refused"),push=RetainedWorkLedger.prototype.push;let injected=false,caught:unknown;const spy=spyOn(RetainedWorkLedger.prototype,"push").mockImplementation(function<T>(this:RetainedWorkLedger,buffer:RetainedWorkBuffer<T>,value:T,turn:RetainedWorkTurn){push.call(this,buffer,value,turn);if(!injected){injected=true;throw cause;}});try{finish(job,w);}catch(error){caught=error;}finally{spy.mockRestore();}expect(injected).toBe(true);expect(caught).toBe(cause);expect(w.last.cpu).toBeGreaterThan(0);expect(w.last.receipt.copiedBytes).toBeGreaterThan(0);job.cancel();expect(retire(job,w)).toBe(false);expect(projection(source)).toBe(before);});
test("exact PDF semantic completion settles final ownership without a second algorithm debit",()=>{let maximum=0;{const w=bank(),job=new PdfWriteJob(input(),limits);maximum=finish(job,w);retire(job,w);}expect(maximum).toBeGreaterThan(1);for(const quantum of law.quanta){const w=bank(),job=new PdfWriteJob(input(),{...limits,maxWork:maximum});expect(finish(job,w,quantum)).toBe(maximum);retire(job,w);}const w=bank(),job=new PdfWriteJob(input(),{...limits,maxWork:maximum-1});expect(()=>finish(job,w)).toThrow("drawing.export.pdf-work-limit-exceeded");job.cancel();retire(job,w);});
test("funded PDF arc conversion retains exact direction and agrees with original independent renderers",async()=>{const row=law.arcCase,base=input().nodes.at(0);if(base===undefined||base.content.kind!=="path")throw Error("Actual PDF arc source absent");const segments:PathSegment[]=[{kind:"move",to:[0,1]},{kind:"arc",rx:1,ry:1,rotation:0,largeArc:false,sweep:true,to:[2,1]},{kind:"close"}];expect<readonly object[]>(segments).toEqual(row.segments);for(const quantum of law.quanta){const source:ScenePlanRead={assets:[],nodes:[{...base,content:{...base.content,segments}}] satisfies ScenePlanNode[]},before=projection(source),w=bank(),job=new PdfWriteJob(source,limits);finish(job,w,quantum);const output=job.result(),bytes=Buffer.concat(Array.from({length:output.length},(_,at)=>{const page=output.at(at);if(page===undefined)throw Error("Actual PDF arc page missing");return Buffer.from(page);})),[actual]=await pdfPixels([bytes]),foreign=await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="512" height="256" viewBox="0 0 2 1"><path d="'+row.svg+'" fill="red"/></svg>')).flatten({background:"white"}).ensureAlpha().raw().toBuffer(),foreignSamples=Uint8Array.from({length:8},(_,at)=>foreign[(128*512+128+256*Math.floor(at/4))*4+at%4]!);if(actual===undefined)throw Error("Independent PDF arc samples missing");for(let at=0;at<actual.length;at++){expect(Math.abs(actual[at]!-row.expected[at]!)).toBeLessThanOrEqual(row.channelTolerance);expect(Math.abs(actual[at]!-foreignSamples[at]!)).toBeLessThanOrEqual(row.channelTolerance);}retire(job,w);expect(projection(source)).toBe(before);}},120000);

test("PDF conic paint covers the full radius-corrected arc", async () => {
 const base = input().nodes.at(0)!;
 const segments = arcConic.segments as PathSegment[];
 const [rx, ry] = arcConic.explicitRadii as [number, number];
 const explicit = segments.map(segment => segment.kind === "arc" ? { ...segment, rx, ry } : segment);
 const render = (segments: PathSegment[]) => {
  const source: ScenePlanRead = { assets: [], nodes: [{
   ...base,
   content: { kind: "path", segments, fillRule: "nonzero", fill: arcConic.fill as Extract<ScenePlanNode["content"], { kind: "path" }>["fill"], stroke: null },
  }] };
  const w = bank(), job = new PdfWriteJob(source, { ...limits, viewBox: arcConic.viewBox as [number, number, number, number] });
  try {
   finish(job, w);
   const pages = job.result();
   return Buffer.concat(Array.from({ length: pages.length }, (_, at) => Buffer.from(pages.at(at)!)));
  } finally { retire(job, w); }
 };
 const [, , width, height] = arcConic.viewBox as [number, number, number, number];
 const expected = await pdfNodePixels(render(explicit), width, height);
 expect(Array.from(expected.subarray(0, 4))).toEqual(arcConic.rgba);
 expect(await pdfNodePixels(render(segments), width, height)).toEqual(expected);
});

test("PDF effect bounds retain the painted portion of a radius-corrected arc", async () => {
 const base = input().nodes.at(0)!;
 const source: ScenePlanRead = { assets: [], nodes: [{
  ...base,
  groups: [{ id: "blurred", opacity: 1, blendMode: "normal", effect: { blur: 1 } }],
  content: { kind: "path", segments: arcConic.segments as PathSegment[], fillRule: "nonzero", fill: { kind: "solid", color: [1, 0, 0, 1] }, stroke: null },
 }] };
 const viewBox = arcConic.viewBox as [number, number, number, number];
 const [, , width, height] = viewBox;
 const w = bank(), job = new PdfWriteJob(source, { ...limits, viewBox });
 let bytes: Buffer;
 try {
  finish(job, w);
  const pages = job.result();
  bytes = Buffer.concat(Array.from({ length: pages.length }, (_, at) => Buffer.from(pages.at(at)!)));
 } finally { retire(job, w); }
 const actual = await pdfNodePixels(bytes, width, height);
 const oracle = await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" viewBox="' + viewBox.join(" ") + '"><path d="M0 -20 A20 1 0 0 1 0 20 Z" fill="red"/></svg>')).flatten({ background: "white" }).ensureAlpha().raw().toBuffer();
 expect(Array.from(oracle.subarray(0, 4))).toEqual(arcConic.rgba);
 expect(actual).toEqual(new Uint8ClampedArray(oracle));
});

function nestedShadowPdf(viewBox: PdfWriteLimits["viewBox"]): Buffer {
 const base = input().nodes.at(0)!;
 const source: ScenePlanRead = { assets: [], nodes: [{
  ...base,
  groups: [
   { id: "outer", opacity: 1, blendMode: "normal", effect: nestedShadow.outer },
   { id: "shadow", opacity: 1, blendMode: "normal", effect: { blur: nestedShadow.inner.blur, shadow: { ...nestedShadow.inner.shadow, color: nestedShadow.inner.shadow.color as [number, number, number, number] } } },
  ],
  content: { kind: "path", segments: nestedShadow.segments as PathSegment[], fillRule: "nonzero", fill: { kind: "solid", color: [0, 0, 0, 1] }, stroke: null },
 }] };
 const w = bank(), job = new PdfWriteJob(source, { ...limits, viewBox, maxOutputBytes: 1 << 20 });
 try {
  finish(job, w);
  const pages = job.result();
  return Buffer.concat(Array.from({ length: pages.length }, (_, at) => Buffer.from(pages.at(at)!)));
 } finally { retire(job, w); }
}

test("PDF effects retain a nested shadow whose path lies outside the export", async () => {
 const viewBox = nestedShadow.viewBox as [number, number, number, number];
 const [, , width, height] = viewBox;
 const bytes = nestedShadowPdf(viewBox);
 const actual = await pdfNodePixels(bytes, width, height);
 const oracle = await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" viewBox="' + viewBox.join(" ") + '"><rect x="38" y="10" width="12" height="14" fill="red"/></svg>')).flatten({ background: "white" }).ensureAlpha().raw().toBuffer();
 const [x,y] = nestedShadow.sample as [number, number], at=(y*width+x)*4;
 expect(Array.from(oracle.subarray(at,at+4))).toEqual(nestedShadow.rgba);
 expect(Array.from(actual.subarray(at,at+4))).toEqual(nestedShadow.rgba);
});

test("PDF horizontal shadows keep a narrow effect raster at full resolution", async () => {
 const viewBox = nestedShadow.widerViewBox as [number, number, number, number];
 const [, , width, height] = viewBox;
 const bytes = nestedShadowPdf(viewBox);
 const image = /\/Subtype \/Image \/Width (\d+) \/Height (\d+)/.exec(bytes.toString("latin1"));
 expect(image).not.toBeNull();
 expect([Number(image![1]),Number(image![2])]).toEqual(nestedShadow.effectImage);
 const actual = await pdfNodePixels(bytes, width, height);
 const [x,y] = nestedShadow.sample as [number, number];
 const at=((nestedShadow.viewBox[1]!+y)*width+nestedShadow.viewBox[0]!+x)*4;
 expect(Array.from(actual.subarray(at,at+4))).toEqual(nestedShadow.rgba);
});

test("PDF renders a thin blurred drawing wider than the full-resolution image limit",async()=>{
 const row=rasterGeometry.effectRaster.thin,viewBox=row.page as [number,number,number,number];
 const [, , width,height]=viewBox, base=input().nodes.at(0)!;
 const source: ScenePlanRead = { assets: [], nodes: [{
  ...base, groups: [{id:"blurred",opacity:1,blendMode:"normal",effect:{blur:0.1}}],
  content: {kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[width,0]},{kind:"line",to:[width,height]},{kind:"line",to:[0,height]},{kind:"close"}],fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null},
 }] };
 const w=bank(),job=new PdfWriteJob(source,{...limits,viewBox,maxOutputBytes:1<<22});
 let bytes:Buffer;
 try {
  finish(job,w,4096);
  const pages=job.result();
  bytes=Buffer.concat(Array.from({length:pages.length},(_,at)=>Buffer.from(pages.at(at)!)));
 }finally{
  const {job: closing, output}=job.intoRetirement();
  finishRetirement(()=>w.run(closing,work=>closing.advance(4096,work),4096).result.done);
  if(output!==null)finishRetirement(()=>w.run(output,work=>output.advance(4096,work),4096).result.done);
  conserved(w);
 }
 const image=/\/Subtype \/Image \/Width (\d+) \/Height (\d+)/.exec(bytes.toString("latin1"));
 expect(image).not.toBeNull();
 expect(Number(image![1])).toBeLessThanOrEqual(row.maxSide);
 expect(Number(image![1])).toBeGreaterThan(width);
 const rendered=await pdfNodePixels(bytes,width,height),at=(Math.floor(height/2)*width+Math.floor(width/2))*4;
 const [red,green,blue,alpha]=rendered.subarray(at,at+4);
 expect([red,alpha]).toEqual([255,255]);
 expect(green).toBe(blue);
 expect(green).toBeLessThanOrEqual(row.maximumOtherChannel);
});

test("PDF preserves an inactive matte and keeps scanning for painted members",async()=>{
 const base=input().nodes.at(0)!,viewBox=inactiveMatte.viewBox as [number,number,number,number], [, , width,height]=viewBox;
 const color=[1,0,0,1] as const, white=[1,1,1,1] as const;
 const group={id:"painted",blendMode:"normal",opacity:1} as const;
 const matte={id:"painted#mask",blendMode:"maskAlpha",opacity:1} as const;
 const geometry={kind:"path",segments:inactiveMatte.segments as PathSegment[],fillRule:"nonzero",stroke:null} as const;
 for(const row of inactiveMatte.cases){
  const nodes: ScenePlanNode[] = [
   {...base,id:"painted",groups:[group],content:{...geometry,fill:{kind:"solid",color}}},
   {...base,id:"mask",visible:row.visible,opacity:row.opacity,groups:[group,matte],content:{...geometry,fill:{kind:"solid",color:white}}},
  ];
  if("extraVisible" in row&&row.extraVisible)nodes.push({...nodes[1]!,id:"active",visible:true,opacity:1});
  const w=bank(),job=new PdfWriteJob({assets:[],nodes},{...limits,viewBox});
  let bytes:Buffer;
  try {
   finish(job,w);
   const pages=job.result();
   bytes=Buffer.concat(Array.from({length:pages.length},(_,at)=>Buffer.from(pages.at(at)!)));
  }finally{retire(job,w);}
  const rendered=await pdfNodePixels(bytes,width,height),at=(Math.floor(height/2)*width+Math.floor(width/2))*4;
  expect(Array.from(rendered.subarray(at,at+4)),row.name).toEqual([255,255-row.expected[3]!,255-row.expected[3]!,255]);
 }
});

test("PDF does not spend the export budget on a completely clipped group",async()=>{
 const base=input().nodes.at(0)!,viewBox=inactiveMatte.viewBox as [number,number,number,number], [, , width,height]=viewBox;
 const group={id:"painted",blendMode:"normal",opacity:1} as const;
 const matte={id:"painted#mask",blendMode:"maskAlpha",opacity:1} as const;
 const geometry={kind:"path",segments:inactiveMatte.segments as PathSegment[],fillRule:"nonzero",stroke:null} as const;
 const nodes: ScenePlanNode[] = [
  {...base,id:"painted",groups:[group],content:{...geometry,fill:{kind:"conicGradient",cx:4,cy:4,angle:0,stops:[{offset:0,color:[1,0,0,1]},{offset:1,color:[0,1,0,1]}]}}},
  {...base,id:"hidden",visible:false,groups:[group,matte],content:{...geometry,fill:{kind:"solid",color:[1,1,1,1]}}},
  {...base,id:"remaining",transform:[0.5,0,0,0.5,0,0],content:{...geometry,fill:{kind:"solid",color:[0,0,1,1]}}},
 ];
 for(const effect of [undefined,{blur:1}]){
  const scene=nodes.map(node=>({...node,groups:node.groups.length?[{...group,effect},...Array.from({length:node.groups.length-1},(_,at)=>node.groups.at(at+1)!)]:[]}));
  const w=bank(),job=new PdfWriteJob({assets:[],nodes:scene},{...limits,viewBox,maxOutputBytes:4096});
  let bytes:Buffer;
  try {
   finish(job,w);
   const pages=job.result();
   bytes=Buffer.concat(Array.from({length:pages.length},(_,at)=>Buffer.from(pages.at(at)!)));
  }finally{retire(job,w);}
  const pdf=bytes.toString("latin1");
  expect(pdf).not.toContain("/ShadingType 4");
  expect(pdf).not.toContain("/Subtype /Image");
  const rendered=await pdfNodePixels(bytes,width,height);
  const sample=(x:number,y:number)=>Array.from(rendered.subarray((y*width+x)*4,(y*width+x)*4+4));
  expect(sample(1,1)).toEqual([0,0,255,255]);
  expect(sample(width-1,height-1)).toEqual([255,255,255,255]);
 }
});
