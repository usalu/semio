import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import ts from "typescript";
const script = fs.readFileSync(new URL("selected-media-ts-anchors.mjs", import.meta.url), "utf8");
const changes = JSON.parse(script.match(/const changes = ([\s\S]*?);\nconst outputs = new Map\(\);/)[1]);
function staged(suffix) {
  const rows = changes.filter(x => x.file.endsWith(suffix));
  let value = rows[0].create ?? fs.readFileSync(rows[0].file, "utf8");
  for (const row of rows) { if (row.append !== undefined) value += row.append; else if (row.from !== undefined) { assert.equal(value.split(row.from).length, 2); value = value.replace(row.from, () => row.to); } }
  return value;
}
function compile(source, imports) {
  const result = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true }, reportDiagnostics: true });
  assert.deepEqual(result.diagnostics.filter(d => d.category === ts.DiagnosticCategory.Error), []);
  const exports = {};
  const context = { exports, module: { exports }, require: id => { if (!(id in imports)) throw Error(id); return imports[id]; }, TextEncoder, TextDecoder, Uint8Array, Array, BigInt, Number, Object, Error, Promise, setTimeout, performance };
  vm.runInNewContext(result.outputText, context);
  return exports;
}
const lifeSuffix = "🎬️media/🚚️lifecycle/🟦️.ts";
const lifeRows = changes.filter(x => x.file.endsWith(lifeSuffix));
const lifeSource = staged(lifeSuffix);
const imports = {};
for (const specifier of [...lifeSource.matchAll(/from "([^"]+)"/g)].map(x => x[1])) {
  if (specifier.includes("media/🟦️.ts")) imports[specifier] = { MEDIA_PLAYBACK_OUTPUT_PORT: "playback:out" };
  else if (specifier.includes("SegmentedDownload")) imports[specifier] = { SEGMENTED_DOWNLOAD_CONTRACT: { maximumTotalBytes: 134217728, maximumOutstandingChunks: 32768, chunkBytes: 4096 } };
  else if (specifier.includes("continuation")) imports[specifier] = { hostContinuations: { yieldContinuation: async () => {} } };
  else if (specifier.includes("schema")) imports[specifier] = { const: { maximumDurationMs: 300000, pollIntervalMs: 10, maximumDescriptorBytes: 16384 } };
}
const lifecycle = compile(lifeSource, imports);
const selected = compile(staged("📤️file/selected.ts"), { "../🚚️lifecycle/🟦️.ts": lifecycle });
const revision = [0,0,0,0,0,0,0,9,...Array.from({length:24},(_,i)=>128+i)];
const attachment = {kind:"attachment",id:"港/📎",canonicalRevision:revision};
const encode = value => { const bytes = [...new TextEncoder().encode(value)]; return [bytes.length,...bytes]; };
const descriptor = (id=attachment.id, rev=revision, name="résumé-港.pdf") => [1,...encode(id),...rev,...encode(name)];
assert.equal(selected.selectedMediaFilename(descriptor(),attachment),"résumé-港.pdf");
assert.equal(selected.selectedMediaFilename(descriptor(attachment.id,revision,"CON.txt"),attachment),"_CON.txt");
for (const bad of [[],[2],[...descriptor(),0],descriptor("other"),descriptor(attachment.id,[...revision.slice(0,31),255]),[1,1,255,...revision,1,97],[1,128,0],descriptor().slice(0,-1)]) assert.throws(()=>selected.selectedMediaFilename(bad,attachment));
const handle={app_instance_id:17,parent_document_id:"doc",base_revision:9n,operation_id:1n,generation:4n};
function setup(bytes=[1,2]) {
 const calls=[]; const status={handle,state:"complete",applied_progress:1n,checkpoint_available:false,mime_type:"application/pdf",total_bytes:BigInt(bytes.length),detail:"",descriptor:descriptor()};
 const port={readAppDocumentIdentity:async()=>({app_instance_id:17,parent_document_id:"doc",base_revision:9n}),submitMediaExport:async(...args)=>{calls.push(["submit",...args]);return handle},pollMediaExport:async()=>status,cancelMediaExport:async()=>{calls.push(["cancel"])},takeMediaExportChunk:async()=>({handle,data:Uint8Array.from(bytes),terminal:true})};
 const sinkFactory=async(name,mime)=>{calls.push(["open",name,mime]);return {write:async data=>calls.push(["write",...data]),close:async()=>calls.push(["close"]),abort:async()=>calls.push(["abort"])} };
 const abort=new AbortController(); const operation={instanceId:17,parentDocumentId:"doc",outputPort:"pdf.attachment",attachment,port,signal:abort.signal,current:()=>true,progress:()=>{},sinkFactory,yieldTurn:async()=>{}};return {status,calls,operation,abort,port};
}
let a=setup(); assert.equal(await selected.downloadSelectedMedia(a.operation),true); assert.deepEqual(a.calls.map(x=>x[0]),["submit","open","write","close"]);
a=setup([]);assert.equal(await selected.downloadSelectedMedia(a.operation),true);assert.deepEqual(a.calls.map(x=>x[0]),["submit","open","close"]);
a=setup();a.status.mime_type="invalid";await assert.rejects(()=>selected.downloadSelectedMedia(a.operation));assert.ok(!a.calls.some(x=>x[0]==="open"));
a=setup();a.status.descriptor[15]^=1;await assert.rejects(()=>selected.downloadSelectedMedia(a.operation));assert.ok(!a.calls.some(x=>x[0]==="open"));
a=setup();a.status.total_bytes=3n;await assert.rejects(()=>selected.downloadSelectedMedia(a.operation));assert.ok(a.calls.some(x=>x[0]==="abort")&&!a.calls.some(x=>x[0]==="close"));
a=setup();a.port.pollMediaExport=async()=>{a.abort.abort();return a.status};assert.equal(await selected.downloadSelectedMedia(a.operation),false);assert.deepEqual(a.calls.map(x=>x[0]),["submit","cancel"]);

const maxBytes=134217728, page=new Uint8Array(4096); let reads=0, writes=0, last=0;
const h={app_instance_id:17,parent_document_id:"doc",base_revision:9n,operation_id:2n,generation:4n};
const largePort={submitMediaExport:async()=>h,pollMediaExport:async()=>({handle:h,state:"complete",applied_progress:0n,checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:BigInt(maxBytes),detail:"",descriptor:[1]}),cancelMediaExport:async()=>{},takeMediaExportChunk:async()=>{reads++;return reads<=32768?{handle:h,data:page,terminal:false}:{handle:h,data:new Uint8Array(),terminal:true}}};
assert.equal(await lifecycle.receiveSelectedMediaExportBytes({instanceId:17,parentDocumentId:"doc",revision:9n,outputPort:"large",attachment,port:largePort,cancelled:()=>false,progress:()=>{},yieldTurn:async()=>{},now:()=>0},{begin:()=>{},page:(_chunk,completed,total)=>{writes++;last=completed;assert.equal(total,maxBytes)}}),true);
assert.deepEqual([reads,writes,last],[32769,32768,maxBytes]);
reads=0;largePort.takeMediaExportChunk=async()=>{reads++;return {handle:h,data:new Uint8Array([1]),terminal:false}};
await assert.rejects(()=>lifecycle.receiveSelectedMediaExportBytes({instanceId:17,parentDocumentId:"doc",revision:9n,outputPort:"large",attachment,port:largePort,cancelled:()=>false,progress:()=>{},yieldTurn:async()=>{},now:()=>0},{begin:()=>{},page:()=>{}}));
assert.equal(reads,32769);

let clock=0,polls=0,pages=0,cancels=0;
const clockedPort={submitMediaExport:async()=>h,pollMediaExport:async()=>{clock+=200000;polls++;return {handle:h,state:polls<4?"running":"complete",applied_progress:BigInt(polls),checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:2n,detail:"",descriptor:[1]}},cancelMediaExport:async()=>{cancels++},takeMediaExportChunk:async()=>{clock+=200000;pages++;return {handle:h,data:new Uint8Array([pages]),terminal:pages===2}}};
const timedOperation={instanceId:17,parentDocumentId:"doc",revision:9n,outputPort:"large",attachment,port:clockedPort,cancelled:()=>false,progress:()=>{},yieldTurn:async()=>{},now:()=>clock};
assert.equal(await lifecycle.receiveSelectedMediaExportBytes(timedOperation,{begin:()=>{},page:()=>{}}),true);assert.ok(clock>300000);assert.deepEqual([polls,pages,cancels],[4,2,0]);
clock=0;polls=0;pages=0;cancels=0;
await assert.rejects(()=>lifecycle.receiveMediaExportBytes({...timedOperation,attachment:undefined,mediaType:"application/octet-stream"},{begin:()=>{},page:()=>{}}),/deadline/);assert.equal(cancels,1);
clock=0;polls=0;pages=0;cancels=0;clockedPort.pollMediaExport=async()=>{clock+=200000;return {handle:h,state:"running",applied_progress:0n,checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:0n,detail:"",descriptor:[]}};
await assert.rejects(()=>lifecycle.receiveSelectedMediaExportBytes(timedOperation,{begin:()=>{},page:()=>{}}),/deadline/);assert.equal(cancels,1);
clock=0;cancels=0;clockedPort.pollMediaExport=async()=>({handle:h,state:"complete",applied_progress:0n,checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:1n,detail:"",descriptor:[1]});clockedPort.takeMediaExportChunk=async()=>{clock+=300000;return {handle:h,data:new Uint8Array([1]),terminal:true}};
await assert.rejects(()=>lifecycle.receiveSelectedMediaExportBytes(timedOperation,{begin:()=>{},page:()=>{}}),/deadline/);assert.equal(cancels,1);
clock=0;cancels=0;clockedPort.takeMediaExportChunk=async()=>({handle:h,data:new Uint8Array([1]),terminal:false});
await assert.rejects(()=>lifecycle.receiveSelectedMediaExportBytes(timedOperation,{begin:()=>{},page:()=>{clock+=300000}}),/deadline/);assert.equal(cancels,1);
console.log("selected descriptor, cancellation, 128 MiB boundaries and progress-based timeout passed");

for (const kind of ["descriptor", "capacity", "write", "cleanup", "empty", "foreign"]) {
 let takes=0, cancelled=0;
 const failPort={submitMediaExport:async()=>h,pollMediaExport:async()=>({handle:h,state:"complete",applied_progress:0n,checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:kind==="capacity"?134217729n:2n,detail:"",descriptor:[1]}),cancelMediaExport:async()=>{cancelled++;if(kind==="cleanup")throw Error("cancel refused")},takeMediaExportChunk:async()=>{takes++;return {handle:kind==="foreign"?{...h,generation:99n}:h,data:kind==="empty"?new Uint8Array():new Uint8Array([1]),terminal:false}}};
 const op={instanceId:17,parentDocumentId:"doc",revision:9n,outputPort:"large",attachment,port:failPort,cancelled:()=>false,progress:()=>{},yieldTurn:async()=>{},now:()=>0};
 const receiver={begin:()=>{if(kind==="descriptor"||kind==="cleanup")throw Error("invalid descriptor")},page:()=>{if(kind==="write")throw Error("sink write failed")}};
 await assert.rejects(()=>lifecycle.receiveSelectedMediaExportBytes(op,receiver),kind==="cleanup"?/cleanup-unconfirmed/:undefined);
 assert.equal(cancelled,1,kind);assert.equal(takes,["write","empty","foreign"].includes(kind)?1:0,kind);
}
let ordinaryTakes=0, ordinaryCancels=0;
const ordinaryPort={submitMediaExport:async()=>h,pollMediaExport:async()=>({handle:h,state:"complete",applied_progress:0n,checkpoint_available:false,mime_type:"application/octet-stream",total_bytes:1n,detail:"",descriptor:[1]}),cancelMediaExport:async()=>{ordinaryCancels++},takeMediaExportChunk:async()=>{ordinaryTakes++;return ordinaryTakes===1?{handle:h,data:new Uint8Array([1]),terminal:false}:{handle:h,data:new Uint8Array(),terminal:true}}};
await assert.rejects(()=>lifecycle.receiveMediaExportBytes({instanceId:17,parentDocumentId:"doc",revision:9n,outputPort:"ordinary",mediaType:"application/octet-stream",port:ordinaryPort,cancelled:()=>false,progress:()=>{},yieldTurn:async()=>{},now:()=>0},{begin:()=>{throw Error("sink refused")},page:()=>{}}),/sink refused/);
assert.deepEqual([ordinaryTakes,ordinaryCancels],[2,0]);
console.log("selected cleanup refuses immediately, confirms cancellation and preserves failure evidence");
