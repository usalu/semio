/** 🧪️ Executes the staged ReservationActionDispatch class with controlled lane collaborators. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const file=resolve(".cache/drdispatch/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts"),source=readFileSync(file,"utf8");
const start=source.indexOf("export class ReservationActionDispatch");assert(start>=0);
const script=source.slice(start).replace("export class","class")+"\nreturn ReservationActionDispatch;";
let constructed=0,settled=false,invocations=0,closed=0;
class Ingress{constructor(..._args:any[]){constructed++}observeSettlement(){return false}proof(){if(!settled)throw Error("range settlement incomplete");return{kind:"verified"}}}
class Refusal extends Error{detail=null}
const disposition=(request:any,outcome:string,_count:any,_commit:any,_effects:any,reason:any)=>({kind:"browser-actor-action-result",...request,outcome,reason});
const deps:any={
 parseBrowserActorActionRequestV1:(x:any)=>x, BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION:25,
 browserActorUiIntentV1:()=>null,browserActorAppCommandV1:(r:any)=>r.command,
 documentCatchingUpV1:()=>false,ObservedRangeIngressV1:Ingress,admitRangePrepareV1:()=>({requestId:11,scope:{}}),
 createShardCommandIngressPages:()=>[{}],browserActorCommandIngressStatus:()=>"command-complete",
 BrowserActorGuestRefusalV1:Refusal,parseBrowserActorHostEffectBytesV1:(x:any)=>x,parseBrowserActorHistoryPatchBytesV1:(x:any)=>x,
 browserActorActionDisposition:disposition,documentActorRecoveryStepV1:()=>({memory:{}}),requestDocumentActorRecoveryV1:()=>{},
 browserActorGuestRefusalReasonV1:()=>"guest",browserActorAdmissionRefusalReasonV1:(x:any)=>x,
};
const names=Object.keys(deps),Ctor=new Function(...names,new Bun.Transpiler({loader:"ts"}).transformSync(script))(...names.map(n=>deps[n]));
function fixture(marked:boolean,commandId="prepareLayersRange"){
 const fields={scope:{spaceId:"s",documentId:"d"},surface:{surfaceId:"v",windowKindId:"w"}};
 const session:any={pendingUiPatch:null,viewRefresh:null,lease:{fields:()=>fields,renderSurfaces:()=>({treeRange:marked})},windowKeys:new Set(["w"]),renderedSurfaceRevisions:new Map([["w",1]]),generation:7n,lastActionSequence:0,child:{},documentBinding:{},documentBackboneReady:true,artifact:{artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{}},coldApplied:null,coldTransfer:null};
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokeCommandPage:async()=>{invocations++;return{}}},patches:{driveTurnResult:async(_v:any,_c:any,_a:any,p:any)=>{p.frames++;return 0}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){closed++}}};
 const request:any={payload:{kind:"app-command"},scope:fields.scope,verifiedSurfaceId:"v",appChannelVersion:25,activationGeneration:"7",instanceId:0,surfaceRevision:1,actionSequence:1,command:{bytes:new Uint8Array([1]),surfaceKey:"w",commandId,commandOwner:"app",arguments:{}}};
 return{dispatch:new Ctor(hub),request}
}
settled=true;let f=fixture(true);let result=await f.dispatch.dispatchAction(f.request);assert.equal(result.outcome,"guest-applied");assert.deepEqual(result.rangeProof,{kind:"verified"});assert.equal(constructed,1);
settled=false;f=fixture(true);result=await f.dispatch.dispatchAction(f.request);assert.equal(result.outcome,"rejected");assert.equal(result.rangeProof,undefined);assert.equal(closed,1);
const prior=invocations;f=fixture(false);result=await f.dispatch.dispatchAction(f.request);assert.equal(result.outcome,"rejected");assert.equal(invocations,prior);
f=fixture(false,"ordinaryCommand");result=await f.dispatch.dispatchAction(f.request);assert.equal(result.outcome,"guest-applied");assert.equal(result.rangeProof,undefined);
console.log("PASS staged dispatch descriptor guard and no unconfirmed range proof");
