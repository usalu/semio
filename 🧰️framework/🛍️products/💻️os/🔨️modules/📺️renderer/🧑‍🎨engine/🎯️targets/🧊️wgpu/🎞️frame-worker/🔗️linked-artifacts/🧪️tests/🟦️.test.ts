import { expect, test } from "bun:test";
import Ajv from "ajv";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import fixture from "./🔣️.json";

if (!("self" in globalThis)) Object.defineProperty(globalThis, "self", { value: {}, configurable: true });
if (!globalThis.self.location) Object.defineProperty(globalThis.self, "location", { value: { search: "" }, configurable: true });
const { readWgpuKeptArchiveV1, linkedWgpuHandleV1, installWgpuLinkedArtifacts, retireWgpuLinkedArtifacts } = await import("../🟦️.ts");
const { typedMediaPlugins, pendingHostIo, scope } = await import("../../🧵️state/🟦️.ts");
const { createWgpuLinkedReadsV1, offerWgpuLinkedRead } = await import("../../../🐚️plugin-bridge/🔗️linked-read/🟦️.ts");

test("folder archive reads use the original document, abort signal and exact bytes", async () => {
  const valid=new Ajv().compile({type:"object",required:["document","archive","baseRevision","instance"],properties:{document:{type:"object",required:["documentId","storage","target"]},archive:{type:"array",items:{type:"integer",minimum:0,maximum:255}},baseRevision:{type:"string"},instance:{type:"integer"}}});
  expect(valid(fixture)).toBe(true);
  const controller=new AbortController();let request:unknown;let forwarded:AbortSignal|undefined;
  const bytes=await readWgpuKeptArchiveV1(fixture.document as never,controller.signal,async (raw,_bytes,signal)=>{request=JSON.parse(raw);forwarded=signal;return JSON.stringify({status:200,bodyBase64:btoa(String.fromCharCode(...fixture.archive))});});
  expect(request).toEqual({op:"backbone-folder",verb:"read",uri:"folder:///work/project",documentId:"drawing"});
  expect(forwarded).toBe(controller.signal);expect(bytes).toEqual(Uint8Array.from(fixture.archive));
  expect(await readWgpuKeptArchiveV1(fixture.document as never,controller.signal,async()=>JSON.stringify({status:404}))).toBeNull();
  controller.abort();
  await expect(readWgpuKeptArchiveV1(fixture.document as never,controller.signal,async()=>{throw Error("unexpected");})).rejects.toThrow();
});

test("typed actor identity keeps its full revision and exact instance retirement", async () => {
  const calls:string[]=[];
  const handle={createApp:async()=>fixture.instance,destroyApp:async(id:number)=>{calls.push(String(id));},readAppDocumentIdentity:async()=>({appInstanceId:fixture.instance,parentDocumentId:"drawing",baseRevision:fixture.baseRevision})};
  const adapted=linkedWgpuHandleV1(handle as never);const instance=await adapted.createApp("editor");
  expect(await adapted.readAppDocumentIdentity(instance)).toEqual({app_instance_id:fixture.instance,parent_document_id:"drawing",base_revision:BigInt(fixture.baseRevision)});
  await adapted.destroyApp(instance);expect(calls).toEqual([String(fixture.instance)]);
});

test("worker source resolves an admitted live program through the typed export door", async () => {
  const identity={appInstanceId:fixture.instance,parentDocumentId:fixture.document.documentId,baseRevision:"3"};
  const handle={
    manifest:{apps:[{id:fixture.app,dialect:fixture.link.target.dialect}]},
    readAppDocumentIdentity:async()=>identity,
    submitMediaExport:async(id:number,_port:string,document:string,revision:bigint)=>({app_instance_id:id,parent_document_id:document,operation_id:1n,base_revision:revision,generation:1n}),
    pollMediaExport:async(_id:number,operation:unknown)=>({handle:operation,state:"complete",applied_progress:1n,checkpoint_available:false,mime_type:"application/vnd.semio.pack",total_bytes:BigInt(fixture.archive.length),detail:"",descriptor:[]}),
    takeMediaExportChunk:async(_id:number,operation:unknown)=>({handle:operation,data:Uint8Array.from(fixture.archive),terminal:true}),
    cancelMediaExport:async()=>{},
  };
  const answered:unknown[]=[];const owner=createWgpuLinkedReadsV1(fixture.plugin,{capture:()=>({complete:async outcome=>{answered.push(outcome);}}),publish:()=>{},report:(_id,error)=>{throw error;}});
  typedMediaPlugins.set(fixture.plugin,handle as never);installWgpuLinkedArtifacts();
  try{
    owner.admit(fixture.instance,fixture.plugin,fixture.app);
    expect(offerWgpuLinkedRead(fixture.instance,{tag:"link-resolve",val:{req:1n,link:new TextEncoder().encode(JSON.stringify(fixture.link))}})).toBe(true);
    for(let i=0;i<100&&answered.length===0;i++)await new Promise(resolve=>setTimeout(resolve,2));
    expect(answered).toEqual([{ok:Uint8Array.from(fixture.archive)}]);
  }finally{owner.dispose();retireWgpuLinkedArtifacts();typedMediaPlugins.delete(fixture.plugin);}
});

test("worker reads a kept document and retires its temporary typed instance", async () => {
  const calls:string[]=[];const archive=encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]} as never);
  const oldPost=scope.postMessage;
  scope.postMessage=((message:{kind:string;requestId:number;request:string})=>{
    if(message.kind!=="host-io")return;
    const request=JSON.parse(message.request);
    const reply=request.op==="local-catalog-read"?{documents:[fixture.document]}:{status:200,bodyBase64:btoa(String.fromCharCode(...archive))};
    queueMicrotask(()=>{const pending=pendingHostIo.get(message.requestId);pendingHostIo.delete(message.requestId);pending?.resolve(JSON.stringify(reply));});
  }) as typeof scope.postMessage;
  const handle={
    manifest:{apps:[{id:fixture.app,dialect:fixture.link.target.dialect,io:{artifactSchema:fixture.schema}}]},
    createApp:async()=>{calls.push("create");return fixture.instance+1;},
    destroyApp:async()=>{calls.push("destroy");},
    loadAppDocumentArchive:async()=>{calls.push("load");},
    readAppDocumentIdentity:async(id:number)=>({appInstanceId:id,parentDocumentId:id===fixture.instance?null:fixture.document.documentId,baseRevision:"3"}),
    submitMediaExport:async(id:number,_port:string,document:string,revision:bigint)=>({app_instance_id:id,parent_document_id:document,operation_id:1n,base_revision:revision,generation:1n}),
    pollMediaExport:async(_id:number,operation:unknown)=>({handle:operation,state:"complete",applied_progress:1n,checkpoint_available:false,mime_type:"application/vnd.semio.pack",total_bytes:BigInt(fixture.archive.length),detail:"",descriptor:[]}),
    takeMediaExportChunk:async(_id:number,operation:unknown)=>({handle:operation,data:Uint8Array.from(fixture.archive),terminal:true}),
    cancelMediaExport:async()=>{},
  };
  const answered:unknown[]=[];const owner=createWgpuLinkedReadsV1(fixture.plugin,{capture:()=>({complete:async outcome=>{answered.push(outcome);}}),publish:()=>{},report:(_id,error)=>{throw error;}});
  typedMediaPlugins.set(fixture.plugin,handle as never);installWgpuLinkedArtifacts();
  try{
    owner.admit(fixture.instance,fixture.plugin,fixture.app);
    offerWgpuLinkedRead(fixture.instance,{tag:"link-resolve",val:{req:2n,link:new TextEncoder().encode(JSON.stringify(fixture.link))}});
    for(let i=0;i<100&&answered.length===0;i++)await new Promise(resolve=>setTimeout(resolve,2));
    expect(answered).toEqual([{ok:Uint8Array.from(fixture.archive)}]);expect(calls).toEqual(["create","load","destroy"]);
  }finally{owner.dispose();retireWgpuLinkedArtifacts();typedMediaPlugins.delete(fixture.plugin);scope.postMessage=oldPost;}
});

test("worker retirement aborts an in-flight catalog lookup", async () => {
  const oldPost=scope.postMessage;const messages:{kind:string}[]=[];
  scope.postMessage=((message:{kind:string})=>{messages.push(message);}) as typeof scope.postMessage;
  const answered:unknown[]=[];const owner=createWgpuLinkedReadsV1(fixture.plugin,{capture:()=>({complete:async outcome=>{answered.push(outcome);}}),publish:()=>{},report:(_id,error)=>{throw error;}});
  installWgpuLinkedArtifacts();
  try{
    owner.admit(fixture.instance,fixture.plugin,fixture.app);
    offerWgpuLinkedRead(fixture.instance,{tag:"link-resolve",val:{req:3n,link:new TextEncoder().encode(JSON.stringify(fixture.link))}});
    for(let i=0;i<100&&!messages.some(message=>message.kind==="host-io");i++)await new Promise(resolve=>setTimeout(resolve,2));
    expect(messages.some(message=>message.kind==="host-io")).toBe(true);
    retireWgpuLinkedArtifacts();
    for(let i=0;i<100&&!messages.some(message=>message.kind==="host-io-cancel");i++)await new Promise(resolve=>setTimeout(resolve,2));
    expect(messages.some(message=>message.kind==="host-io-cancel")).toBe(true);
  }finally{owner.dispose();retireWgpuLinkedArtifacts();scope.postMessage=oldPost;}
});
