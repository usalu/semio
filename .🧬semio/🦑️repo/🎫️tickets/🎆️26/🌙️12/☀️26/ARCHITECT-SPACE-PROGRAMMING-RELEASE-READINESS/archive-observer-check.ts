import assert from "node:assert/strict";
const root=process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/";
const {publishTrackedArchiveV1,receiveArchiveApplicationV1}=await import(root+"🏪️store/👷️worker/📁️folder/📬️archive-receipt/🟦️.ts");
const {artifacts,setWorkerPostTestSink}=await import(root+"🏪️store/👷️worker/🧾️document-state/🟦️.ts");
const {DocumentBrowserActorReservation}=await import(root+"🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts");
const {ActorMutationBarrierV1}=await import(root+"🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts");
const {transferTrackedLegacySendsV1}=await import(root+"🏪️store/👷️worker/📬️tracked-legacy-send/🟦️.ts");
const {routeArchiveDeliveryV1}=await import(root+"📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️archive-routing/🟦️.ts");
const {encodeBackboneWorkerResponse,decodeBackboneWorkerResponse,encodeBackboneWorkerRequest,decodeBackboneWorkerRequest}=await import("@semio-tech/framework/backbone");
const {encodeDocumentArchiveBytes}=await import("@semio-tech/framework/wire-contracts");
const runtime="receipt-observer-check",client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",state:any={runtimeKey:runtime,config:{documentId:runtime,bindings:[]},openClientInstanceId:client,browserActorReservation:null,closed:false,docAbort:new AbortController()},posted:any[]=[];artifacts.set(runtime,state);setWorkerPostTestSink((m:any)=>posted.push(m));
try {
 publishTrackedArchiveV1(state,encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]}));
 const message:any=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(posted[0]));
 const barrier=new ActorMutationBarrierV1(8),actor=Object.create(DocumentBrowserActorReservation.prototype);actor.hub={session:{mutationBarrier:barrier}};state.browserActorReservation=actor;transferTrackedLegacySendsV1(state,actor);
 const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let settled=false;void wait.then(()=>{settled=true});await Promise.resolve();assert.equal(settled,false);
 routeArchiveDeliveryV1({catalog:false,identity:false,observe:()=>true,onCatalog:()=>{},onIdentity:()=>{},onDocument:()=>{throw new Error("unexpected mounted handler")},receipt:status=>{const request:any=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({kind:"document-archive-application-receipt",documentId:runtime,clientInstanceId:client,receiptId:message.archiveReceiptId,status}));assert.equal(receiveArchiveApplicationV1(state,request),true)}});
 assert.equal(await wait,false);pause.release();console.log("observer-only receipt retires the pre-reservation barrier unconfirmed");
} finally {state.docAbort.abort();artifacts.delete(runtime);setWorkerPostTestSink(()=>{});}
