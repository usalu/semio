import { test, expect } from "bun:test";
const root = process.cwd() + "/🧰️framework/";
const os = root + "🛍️products/💻️os/🔨️modules/";
const worker = os + "🏪️store/👷️worker/";
const shell = os + "📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
const { publishTrackedArchiveV1, receiveArchiveApplicationV1 } = await import(worker + "📁️folder/📬️archive-receipt/🟦️.ts");
const { setWorkerPostTestSink } = await import(worker + "🧾️document-state/🟦️.ts");
const { ActorMutationBarrierV1 } = await import(worker + "🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts");
const { handleDocumentEventMessage } = await import(shell + "🧵️backbone-worker/📬️document-event-messages/🟦️.ts");
const { FolderReadBackRouteV1 } = await import(shell + "🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
const { encodeDocumentArchiveBytes } = await import(root + "🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts");
const { encodeBackboneWorkerResponse, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, decodeBackboneWorkerRequest } = await import(root + "🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts");
for (const mode of ["applied", "replaced"] as const) test(`real archive handoff waits for ${mode} rebind`, async () => {
 let complete!: (v:any)=>void, started!:()=>void; const began = new Promise<void>(r=>started=r); const merging = new Promise(r=>complete=r);
 const barrier = new ActorMutationBarrierV1(10), abort = new AbortController(), messages:any[] = [], receipts:any[] = [];
 const owner = { invalidateMutationPreparation: () => barrier.invalidate(), async trackLegacySend(work:any, current:any) { const hold=barrier.admit(); if (!hold) throw Error("admit"); let ok=false; try { await work(); ok=current(); } finally { hold.finish(ok); } } };
 const state:any={config:{documentId:"doc",bindings:[]},openClientInstanceId:"12345678-1234-4123-8123-123456789abc",closed:false,docAbort:abort,browserActorReservation:owner};
 const persistence:any={edited:false,writable:true,suspend(){},async resume(){},async merged(){}};
 const plugin:any={pluginId:"plugin",mergeAppDocumentArchive:async()=>{started(); return await merging;}};
 const session:any={pluginId:"plugin",instanceId:1,app:{id:"app",label:[]}};
 const entry:any={documentId:"doc",clientInstanceId:"12345678-1234-4123-8123-123456789abc",plugin,session,persistenceBindings:[],persistence,readBack:new FolderReadBackRouteV1(persistence,true),creationMount:null};
 const sessions = new Map([["doc",entry]]);
 const core:any={localDocumentOwnerRegistry:{acquire:()=>({})},localSourceRevisions:{acquire:()=>null},localSourceRefreshRef:{current(){}},documents:{takesLoadedArchiveV1:()=>false,documentSwitchesV1:{current:()=>({})}},keyboard:{held:{finishFor:async()=>{}}},documentLoadGateRef:{current:{begin:()=>()=>{}}}};
 setWorkerPostTestSink((m:any)=>messages.push(m));
 try {
  publishTrackedArchiveV1(state,encodeDocumentArchiveBytes({parent_pack:[],parent_spr:[],members:[]}));
  const message=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(messages[0]));
  const pause=barrier.pause(); expect(pause).not.toBeNull();
  handleDocumentEventMessage({message,openDocumentSessionsRef:{current:sessions},archiveApplicationReceipt:(status:string)=>{const wire=encodeBackboneWorkerRequest({kind:"document-archive-application-receipt",documentId:"doc",clientInstanceId:"12345678-1234-4123-8123-123456789abc",receiptId:message.archiveReceiptId,status});const receipt=decodeBackboneWorkerRequest(wire);receipts.push(receipt);receiveArchiveApplicationV1(state,receipt);},uiTerminologyRef:{current:{}},uiLocaleRef:{current:"en"},core,documentArchivePorts:()=>({}),rebootstrapDiscardedSessionsRef:{current:new Map()},setBootstrapUiByDocument:()=>{},dispatch:()=>{},receiveDocumentBackbone:()=>{}} as any);
  await began; expect(receipts).toHaveLength(0);
  if(mode==="replaced") sessions.set("doc",{...entry} as any);
  complete({kind:"merged",merged:0,ahead:0});
  expect(await pause.wait(new AbortController().signal)).toBe(mode==="applied");
  expect(receipts.map(r=>r.status)).toEqual([mode==="applied"?"applied":"unavailable"]);
  pause.release(); barrier.close();
 } finally {abort.abort();setWorkerPostTestSink(null);}
});
