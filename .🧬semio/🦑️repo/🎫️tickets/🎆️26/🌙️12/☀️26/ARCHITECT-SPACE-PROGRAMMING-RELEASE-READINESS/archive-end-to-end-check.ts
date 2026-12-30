import assert from "node:assert/strict";
const root = process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/";
const { publishTrackedArchiveV1, receiveArchiveApplicationV1 } = await import(root + "🏪️store/👷️worker/📁️folder/📬️archive-receipt/🟦️.ts");
const { artifacts, setWorkerPostTestSink } = await import(root + "🏪️store/👷️worker/🧾️document-state/🟦️.ts");
const { DocumentBrowserActorReservation } = await import(root + "🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts");
const { ActorMutationBarrierV1 } = await import(root + "🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts");
const { transferTrackedLegacySendsV1 } = await import(root + "🏪️store/👷️worker/📬️tracked-legacy-send/🟦️.ts");
const { handleDocumentEventMessage } = await import(root + "📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts");
const { encodeDocumentArchiveBytes } = await import("@semio-tech/framework/wire-contracts");
const { encodeBackboneWorkerResponse, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, decodeBackboneWorkerRequest } = await import("@semio-tech/framework/backbone");
const runtime="receipt-light-test", client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", gate=Promise.withResolvers<void>();
const state:any={runtimeKey:runtime,config:{documentId:runtime,bindings:[]},openClientInstanceId:client,browserActorReservation:null,closed:false,docAbort:new AbortController()};
const entry:any={documentId:runtime,clientInstanceId:client,plugin:{},session:{pluginId:"stdio",instanceId:7,app:{id:"text",label:{en:"Text"}}},persistenceBindings:[],persistence:{writable:true},readBack:{archive:async()=>{await gate.promise;return "held"}},creationMount:null,rejectReady:()=>{}};
const sessions={current:new Map([[runtime,entry]])}, posted:any[]=[]; artifacts.set(runtime,state); setWorkerPostTestSink((value:any)=>posted.push(value));
try {
 publishTrackedArchiveV1(state,encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]}));
 const message:any=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(posted[0]));
 console.log("wire receipt IDs",posted[0].archiveReceiptId,message.archiveReceiptId);
 const barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};state.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);
 const statuses:string[]=[];
 const receipt=(status:"applied"|"unavailable")=>{statuses.push(status);const request:any=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({kind:"document-archive-application-receipt",documentId:runtime,clientInstanceId:client,receiptId:message.archiveReceiptId,status}));console.log("decoded receipt",request);assert.equal(receiveArchiveApplicationV1(state,request),true)};
 handleDocumentEventMessage({openDocumentSessionsRef:sessions,dispatch:()=>{},message,archiveApplicationReceipt:receipt,uiTerminologyRef:{current:"native"},uiLocaleRef:{current:"en"},core:{documents:{takesLoadedArchiveV1:()=>false},localDocumentOwnerRegistry:{acquire:()=>({})},localSourceRevisions:{acquire:()=>null}},documentArchivePorts:()=>({}),rebootstrapDiscardedSessionsRef:{current:new Map()},setBootstrapUiByDocument:()=>{}} as any);
 const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let settled=false;void wait.then(()=>{settled=true});await Promise.resolve();assert.equal(settled,false);assert.deepEqual(statuses,[]);gate.resolve();assert.equal(await wait,true);assert.deepEqual(statuses,["applied"]);pause.release();console.log("archive pre-reservation renderer roundtrip passed");
} finally {gate.resolve();state.docAbort.abort();artifacts.delete(runtime);setWorkerPostTestSink(()=>{});}
