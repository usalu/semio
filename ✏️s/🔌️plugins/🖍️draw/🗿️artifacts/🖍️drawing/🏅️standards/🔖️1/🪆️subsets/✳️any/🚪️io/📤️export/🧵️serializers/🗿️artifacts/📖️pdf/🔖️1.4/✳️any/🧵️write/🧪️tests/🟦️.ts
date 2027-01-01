import {bank,close as closeOwner,conserved} from "../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import {ScenePlanCloseJob} from "../../../../../../../../../🧬️schema/🎬️scene/🧹️retire/🟦️.ts";
import {DocumentSceneJob,type DocumentSceneLimits,type DrawingSceneSource} from "../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🎟️owned/🟦️.ts";
/** 🧫️ PDFium and PDF.js validate actual paged writer bytes against neutral pixels and Sharp SVG. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import {pdfNodePixels as renderNode,pdfPixels as render} from "./🔮️oracle/🟦️.ts";
import {PdfWriteJob,type PdfWriteLimits} from "../🟦️.ts";
import cancellation from "./🧫️fixtures/⏹️cancellation/🔣️.json";
import rows from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import documents from "../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json";
import paintStyles from "./🧫️fixtures/🎨️paint/🔣️.json";
import commonStyles from "../../../../../../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/🎨️styles/🔣️.json";
import traces from "../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🔣️.json";
import defaultState from "./default-state.json";
import defaultStateSchema from "./default-state.schema.json";
import xrefFixture from "./xref.json";
import xrefSchema from "./xref.schema.json";
import xrefRecords from "./xref-records.json";
import xrefRecordsSchema from "./xref-records.schema.json";


import {drawingArtifactFixture,drawingLayersFixture} from "../../../../../../../../../🧪️tests/🧫️fixtures/🟦️.ts";
const styles=[...commonStyles,...paintStyles];
const algorithms={maxWork:1e7,trace:traces[0]!.limits,booleans:{tolerance:.005,epsilon:1e-8,maxDepth:32,maxReferences:256,maxEdges:65536,maxParameters:262144,maxAtomicEdges:65536,maxSegments:65536,maxRetainedSegments:262144,maxWork:1e7}};
const limits:PdfWriteLimits={viewBox:[0,0,2,1],maxOutputBytes:65536,maxWork:1e9};
function prepare(document:DrawingSceneSource,limits:DocumentSceneLimits,w:ReturnType<typeof bank>){const job=new DocumentSceneJob(document,limits,algorithms.maxWork);let done=false;for(let at=0;!done&&at<1e6;at++)done=w.run(job,work=>job.advance(1,work)).result.done;expect(done).toBe(true);const moved=job.intoRetirement();closeOwner(moved.job,w);if(moved.output===null)throw Error("Original PDF scene preparation failed");return moved.output;}
function finish(job:PdfWriteJob,grant:number,w:ReturnType<typeof bank>){let work=0;for(let at=0;at<1e6;at++){const p=w.run(job,ledger=>job.advance(grant,ledger),grant).result;expect(p.work-work).toBeLessThanOrEqual(grant);work=p.work;if(p.done){const pages=job.result();return Buffer.concat(Array.from({length:pages.length},(_,index)=>{const page=pages.at(index);if(page===undefined)throw Error("Original PDF page absent");expect(page.length).toBeLessThanOrEqual(3072);return Buffer.from(page);}));}expect(()=>job.result()).toThrow();}throw Error("PDF writer failed to terminate");}
function close(job:PdfWriteJob,w:ReturnType<typeof bank>){const moved=job.intoRetirement();closeOwner(moved.job,w);if(moved.output!==null)closeOwner(moved.output,w);return moved;}
test("xref rows retain exact offsets across output page boundaries without per-row backing",async()=>{expect(new Ajv({strict:true}).compile(xrefSchema)(xrefFixture)).toBe(true);const nodes:ScenePlanNode[]=Array.from({length:xrefFixture.nodes},(_,index):ScenePlanNode=>({id:String(index),sourcePath:[index],lockedAncestors:0,groups:[],transform:[1,0,0,1,index%2,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"line",to:[1,1]},{kind:"line",to:[0,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null}}));const w=bank(),job=new PdfWriteJob({assets:[],nodes},{...limits,maxOutputBytes:1000000});let phase="",capacity=0,done=false;for(let i=0;!done&&i<1e6;i++){const before=w.used.retainedCapacityBytes,p=w.run(job,ledger=>job.advance(xrefFixture.quantum,ledger),xrefFixture.quantum).result;if(phase==="xref"||p.phase==="xref")capacity+=w.used.retainedCapacityBytes-before;phase=p.phase;done=p.done;}expect(done).toBe(true);const pages=job.result(),bytes=Buffer.concat(Array.from({length:pages.length},(_,i)=>Buffer.from(pages.at(i)!))),text=bytes.toString("latin1"),xref=Number(/startxref\s+(\d+)\s+%%EOF/.exec(text)![1]),header=/^xref\s+0\s+(\d+)\s*\n/.exec(text.slice(xref))!,entries=text.slice(xref+header[0].length).split("\n").slice(0,Number(header[1]));expect(bytes.length).toBeGreaterThan(xrefFixture.pageBytes);expect(entries.length).toBe(xrefFixture.fixedEntries+xrefFixture.nodes*xrefFixture.entriesPerOpaqueLayer+xrefFixture.reservedFreeEntries);for(let i=1;i<entries.length;i++){expect(entries[i]).toMatch(/^\d{10} 00000 [nf] $/);if(entries[i]!.endsWith(" n "))expect(text.slice(Number(entries[i]!.slice(0,10))).startsWith(`${i} 0 obj\n`)).toBe(true);}console.log("xref retained capacity",capacity);expect(capacity).toBeLessThan(xrefFixture.maxXrefCapacity);const pixels=await renderNode(bytes);expect(pixels[3]).toBe(255);expect(pixels[0]).toBeGreaterThan(200);close(job,w);conserved(w);});
test("xref refusal and cancellation keep partial PDF private under original funding",()=>{const node:ScenePlanNode={id:"one",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"line",to:[1,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null}},w=bank(),job=new PdfWriteJob({assets:[],nodes:[node]},limits);let progress;for(let n=0;n<100000;n++){progress=w.run(job,ledger=>job.advance(1,ledger)).result;if(progress.phase==="xref")break;}expect(progress?.phase).toBe("xref");for(let n=0;n<30;n++)progress=w.run(job,ledger=>job.advance(1,ledger)).result;const before={...w.used},denied=w.run(job,ledger=>job.advance(1,ledger),1,{maximumItems:0});expect(denied.cpu).toBe(0);expect(w.used).toEqual(before);expect(denied.result.phase).toBe("xref");const copyBefore={...w.used},copyDenied=w.run(job,ledger=>job.advance(1,ledger),1,{maximumCopyBytes:0});expect(copyDenied.cpu).toBe(0);expect(w.used).toEqual(copyBefore);expect(copyDenied.result.phase).toBe("xref");expect(()=>job.result()).toThrow();job.cancel();expect(close(job,w).output).toBeNull();conserved(w);});
test("xref bytes remain identical across single and batched work grants",()=>{const node:ScenePlanNode={id:"one",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"line",to:[1,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:[1,0,0,1]},stroke:null}};let expected:ReturnType<typeof finish>|null=null;for(const quantum of [1,7,4096]){const w=bank(),job=new PdfWriteJob({assets:[],nodes:[node]},limits),bytes=finish(job,quantum,w);if(expected===null)expected=bytes;else expect(bytes).toEqual(expected);close(job,w);conserved(w);}});
test("shared opaque graphics state preserves mixed-opacity PDF pixels",async()=>{expect(new Ajv({strict:true}).compile(defaultStateSchema)(defaultState)).toBe(true);const nodes:ScenePlanNode[]=defaultState.opacities.map((opacity,index):ScenePlanNode=>({id:String(index),sourcePath:[index],lockedAncestors:0,groups:[],transform:[1,0,0,1,index,0],visible:true,opacity,blendMode:"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"line",to:[1,1]},{kind:"line",to:[0,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:index?[0,0,1,1]:[1,0,0,1]},stroke:null}}));const w=bank(),job=new PdfWriteJob({assets:[],nodes},limits),bytes=finish(job,4096,w),text=new TextDecoder("latin1").decode(bytes),states=[...text.matchAll(/\d+ 0 obj\n<< \/Type \/ExtGState \/ca ([^ ]+) \/CA ([^ ]+) \/BM \/Normal >>\nendobj/g)];console.log("mixed PDF bytes",bytes.length,"state bodies",states.length,"retained bytes",w.used.retainedCapacityBytes);expect(states.length).toBe(defaultState.expectedStates);expect(states.filter(m=>m[1]==="1"&&m[2]==="1")).toHaveLength(1);const actual=await renderNode(bytes),expected=await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="1" height="1" fill="red"/><rect x="1" width="1" height="1" fill="blue" opacity="0.5"/></svg>')).flatten({background:"white"}).ensureAlpha().raw().toBuffer();for(let i=0;i<actual.length;i++)expect(Math.abs(actual[i]!-expected[i]!)).toBeLessThanOrEqual(1);close(job,w);conserved(w);});
test("shared default leaves non-default fill alpha and blend distinct",async()=>{const nodes:ScenePlanNode[]=defaultState.opacities.map((opacity,index):ScenePlanNode=>({id:String(index),sourcePath:[index],lockedAncestors:0,groups:[],transform:[1,0,0,1,index,0],visible:true,opacity,blendMode:index&&defaultState.blend==="multiply"?"multiply":"normal",content:{kind:"path",segments:[{kind:"move",to:[0,0]},{kind:"line",to:[1,0]},{kind:"line",to:[1,1]},{kind:"line",to:[0,1]},{kind:"close"}] satisfies PathSegment[],fillRule:"nonzero",fill:{kind:"solid",color:index?[0,0,1,1]:[1,0,0,defaultState.fillAlpha]},stroke:null}}));const w=bank(),job=new PdfWriteJob({assets:[],nodes},limits),bytes=finish(job,4096,w),text=new TextDecoder("latin1").decode(bytes);expect(text).toContain("/ca 0.5 /CA 1 /BM /Normal");expect(text).toContain("/ca 0.5 /CA 0.5 /BM /Multiply");const actual=await renderNode(bytes),expected=await sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect width="1" height="1" fill="red" fill-opacity="0.5"/><rect x="1" width="1" height="1" fill="blue" opacity="0.5"/></svg>')).flatten({background:"white"}).ensureAlpha().raw().toBuffer();for(let i=0;i<actual.length;i++)expect(Math.abs(actual[i]!-expected[i]!)).toBeLessThanOrEqual(1);close(job,w);conserved(w);});
test("neutral PDF bodies and xref pages match independent renderer at every work grant",async()=>{
 const admitLimits=new Ajv({strict:true}).compile(schema);for(const row of rows)expect(admitLimits({viewBox:row.viewBox,maxOutputBytes:row.maxOutputBytes,maxWork:row.maxWork})).toBe(true);for(const row of rows)if(row.styles)expect(styles.some(style=>style.name===row.styles)).toBe(true);
 const candidates: {bytes: Uint8Array; reference: Uint8Array; node: Uint8ClampedArray | null; row: typeof rows[number]}[] = [];
 for (const row of rows) for (const grant of [1, 7, 4096]) {
  const source = documents.find(item => item.name === row.source)!;
  const style = styles.find(item => item.name === row.styles);
  const document = {...drawingArtifactFixture(source.document), layers: drawingLayersFixture(style?.layers ?? source.document.layers)};
  const before = structuredClone(document);
  const wallet = bank();
  const owner = prepare(document, {...source.limits, maxNodes: 16}, wallet);
  const job = new PdfWriteJob(owner.borrow(), {...row, viewBox: row.viewBox as [number, number, number, number]});
  const bytes = finish(job, grant, wallet);
  const reference = await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1">${style?.svg ?? '<rect width="2" height="1" fill="red"/>'}</svg>`)).flatten({background: "white"}).ensureAlpha().raw().toBuffer();
  const node = row.styles === "gradient alpha" ? null : await renderNode(bytes);
  candidates.push({bytes, reference, node, row});
  expect(document).toEqual(before);
  expect(close(job, wallet).output).not.toBeNull();
  closeOwner(new ScenePlanCloseJob(owner), wallet);
  conserved(wallet);
 }
 const samples = await render(candidates.map(candidate => candidate.bytes));
 for (const [index, {reference, node, row}] of candidates.entries()) {
  const pixels = samples[index]!;
  expect(pixels.length).toBe(row.expected.length);
  for (const [at, expected] of row.expected.entries()) {
   if (node !== null) expect(Math.abs(pixels[at]! - node[at]!)).toBeLessThanOrEqual(row.channelTolerance);
   expect(Math.abs(pixels[at]! - expected)).toBeLessThanOrEqual(row.channelTolerance);
   expect(Math.abs(pixels[at]! - reference[at]!)).toBeLessThanOrEqual(row.channelTolerance);
  }
 }
},120000);
test("PDF image channel streams preserve original shared raster and alpha",async()=>{
 const pixels=new Uint8Array([255,0,0,255,0,0,255,128]),image={width:2,height:1,pixels},plan:ScenePlanRead={assets:[{id:"image",image}],nodes:[{id:"i",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"image",width:2,height:1}}] satisfies ScenePlanNode[]},w=bank(),job=new PdfWriteJob(plan,limits),bytes=finish(job,1,w),[actual]=await render([bytes]);expect([...(actual ?? [])]).toEqual([255,0,0,255,127,127,255,255]);expect(plan.assets.at(0)!.image.pixels).toBe(pixels);expect(close(job,w).output).not.toBeNull();conserved(w);expect([...pixels]).toEqual([255,0,0,255,0,0,255,128]);
});
test("PDF cancellation and byte/work refusal retain candidates until explicit close",async()=>{
 const source=documents.find(item=>item.name==="rectangle")!;for(const stop of [0,1,7,40,300]){const w=bank(),owner=prepare(drawingArtifactFixture(source.document),source.limits,w),job=new PdfWriteJob(owner.borrow(),limits);if(stop)for(let at=0;at<stop;at++)w.run(job,work=>job.advance(1,work));job.cancel();expect(()=>job.result()).toThrow();expect(close(job,w).output).toBeNull();closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}for(const patch of [{maxOutputBytes:64},{maxWork:1},{viewBox:[0,0,0,1] as const}]){const w=bank(),owner=prepare(drawingArtifactFixture(source.document),source.limits,w),job=new PdfWriteJob(owner.borrow(),{...limits,...patch});expect(()=>finish(job,1,w)).toThrow();expect(close(job,w).output).toBeNull();closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}
});

test("shared PDF cancellation phases keep unpublished pages until explicit retirement",async()=>{const source=documents.find(item=>item.name==="rectangle")!,style=styles.find(item=>item.name===cancellation.styles)!;for(const phase of cancellation.phases){const document={...drawingArtifactFixture(source.document),layers:drawingLayersFixture(style.layers)},w=bank(),owner=prepare(document,source.limits,w),job=new PdfWriteJob(owner.borrow(),limits);let reached=false;for(let turn=0;turn<100000;turn++){const progress=w.run(job,work=>job.advance(cancellation.grant,work),cancellation.grant).result;if(progress.phase===phase){reached=true;break;}if(progress.done)break;}expect(reached).toBe(true);job.cancel();expect(()=>job.result()).toThrow();expect(close(job,w).output).toBeNull();closeOwner(new ScenePlanCloseJob(owner),w);conserved(w);}});

test("paged PDF xref rows preserve the complete free chain across work grants", async () => {
    expect(new Ajv({ strict: true }).compile(xrefRecordsSchema)(xrefRecords)).toBe(true);
    const plan: ScenePlanRead = {
        assets: [{ id: "red", image: { width: 1, height: 1, pixels: Uint8Array.of(255, 0, 0, 255) } }],
        nodes: Array.from({ length: xrefRecords.vectorCount }, (_, index): ScenePlanNode => ({
            id: String(index),
            sourcePath: [index],
            lockedAncestors: 0,
            groups: [],
            transform: [1, 0, 0, 1, index % 2, 0],
            opacity: xrefRecords.opacity,
            blendMode: "normal",
            visible: true,
            content: { kind: "image", asset: "red", width: 1, height: 1 },
        })),
    };
    let expected: ReturnType<typeof finish> | undefined;
    for (const grant of xrefRecords.grants) {
        const wallet = bank();
        const job = new PdfWriteJob(plan, { ...limits, maxOutputBytes: 1 << 20 });
        const bytes = finish(job, grant, wallet);
        const text = bytes.toString("latin1");
        const pointer = /startxref\n(\d+)\n%%EOF/.exec(text);
        if (!pointer) throw Error("PDF xref pointer is missing");
        const xref = text.slice(Number(pointer[1]));
        const header = /^xref\n0 (\d+)\n/.exec(xref);
        if (!header) throw Error("PDF xref header is missing");
        const count = Number(header[1]);
        const entries = xref.slice(header[0].length, header[0].length + count * 20);
        expect(entries.length).toBeGreaterThan(xrefRecords.pageCapacity * 2);
        expect(entries.slice(10, 20)).toBe(" 65535 f \n");
        const free: [id: number, next: number][] = [];
        for (let id = 1; id < count; id++) {
            const row = entries.slice(id * 20, (id + 1) * 20);
            const offset = Number(row.slice(0, 10));
            expect(row).toMatch(/^\d{10} 00000 [nf] \n$/);
            if (row[17] === "f") free.push([id, offset]);
            else expect(text.slice(offset).startsWith(`${id} 0 obj\n`)).toBe(true);
        }
        expect(free.length).toBeGreaterThan(0);
        expect(Number(entries.slice(0, 10))).toBe(free[0]![0]);
        for (const [index, [, next]] of free.entries()) {
            expect(next).toBe(free[index + 1]?.[0] ?? 0);
        }
        if (expected) expect(bytes).toEqual(expected);
        else expected = bytes;
        close(job, wallet);
        conserved(wallet);
    }
    if (!expected) throw Error("PDF xref fixture has no work grants");
    expect([...(await renderNode(expected))]).toEqual(xrefRecords.pixels);
}, 120_000);

test("PDF pattern fill and stroke preserve independent opacity",async()=>{
 const fixture=JSON.parse(await Bun.file(new URL("../../../../../../🧪️tests/🧫️fixtures/🧱️pattern-opacity/🔣️.json",import.meta.url)).text()),row=fixture.scene;
 const assets=row.assets.map((a:any)=>({id:a.id,image:{width:a.width,height:a.height,pixels:Uint8Array.from(a.pixels)}})),nodes=row.nodes.map((n:any,index:number)=>({...n,sourcePath:[index],lockedAncestors:0}));const w=bank(),job=new PdfWriteJob({assets,nodes},{...limits,viewBox:row.viewBox,maxOutputBytes:1048576}),bytes=finish(job,4096,w),text=bytes.toString("latin1");
 expect(text).toContain("/ca 0.25 /CA 1 /BM /Normal");expect(text).toContain("/ca 1 /CA 0.75 /BM /Normal");expect(text).toContain("/SMask");const actual=await renderNode(bytes,32,32),expected=await sharp(Buffer.from(fixture.source)).flatten({background:"white"}).ensureAlpha().raw().toBuffer();for(const point of Object.values(fixture.samples) as number[][]){const at=(point[1]!*32+point[0]!)*4;for(let channel=0;channel<3;channel++)expect(Math.abs(actual[at+channel]!-expected[at+channel]!)).toBeLessThanOrEqual(fixture.pdfChannelTolerance);}close(job,w);conserved(w);
});
