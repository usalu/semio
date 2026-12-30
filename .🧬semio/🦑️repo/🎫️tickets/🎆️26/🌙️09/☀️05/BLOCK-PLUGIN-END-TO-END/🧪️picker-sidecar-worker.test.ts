import { expect,test } from "bun:test";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { useRequestServiceOperationState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { parseBrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { decodeBackboneWorkerResponse, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeBrowserActorHostEffectsV1, verifyBrowserActorPickerCustodyV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { encodePackValue } from "@semio-tech/framework/packs";
import { createBrowserActorAppCommandRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff/command";
import { ReservationTurnEffects } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts";
import { ReservationActionDispatch } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import { PickerActionRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/action-owner.ts";
import { SignedOriginalMediaOwner } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🟦️.ts";
const scenario=JSON.parse(readFileSync(new URL("./🧫️picker-sidecar-worker.json",import.meta.url),"utf8"));
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/";
const fixture=JSON.parse(readFileSync(root+"🎯️action-dispatch/🧪️tests/🔣️.json","utf8"));
const original=JSON.parse(readFileSync(root+"📥️original-media/🧬️schema/🧫️fixture.json","utf8"));
test.each([{...scenario}, {...scenario,originSequence:scenario.responseSequence}])("picker sidecar preserves authenticated direct or deferred origin %#",async(caseScenario)=>{
 const scenario=caseScenario;
 const child={},issued={...original,kind:240,loan:{...original.loan,documentId:fixture.owner.scope.documentId}},fields={scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain",appId:"a"},package:{pluginId:"p"}};
 const lease={fields:()=>fields,browserActorPickerCustodyNegotiated:(candidate:object,app:string,window:string,action:string)=>candidate===child&&app==="a"&&window==="terrain"&&action==="draw"};
 const session:any={mutationBarrier:new ActorMutationBarrierV1(8),child,lease,localEffectTail:Promise.resolve(),localEffectFailure:null,closed:false,pendingUiPatch:null,viewRefresh:null,generation:BigInt(fixture.owner.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:1,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{docAbort:{signal:{aborted:true}},artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}}};
 session.pickerActions=new PickerActionRegistry(()=>({child:session.child,activationGeneration:session.generation,closed:session.closed}),(candidate,action)=>lease.browserActorPickerCustodyNegotiated(candidate,action.appId,action.windowKindId,action.actionId));
 session.pickerActions.issue(child,{activationGeneration:session.generation,sequence:scenario.originSequence,instanceId:0,documentId:issued.loan.documentId,surfaceId:fields.surface.surfaceId,appId:"a",windowKindId:"terrain",windowId:"terrain",actionId:"draw"});
 session.originalMedia=new SignedOriginalMediaOwner(issued.loan.documentId,()=>({child:session.child,bindingGeneration:1n,closed:session.closed}));
 const sent:string[]=[];const raw={status:{tag:"idle"},commandIngress:{kind:4},effects:[{tag:"request-file-open",val:{req:1n,params:{accept:"image/png",importAction:"importMedia",multiple:false,args:{tag:"some",val:encodePackValue({originalMedia:issued})}}}}]};
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokeCommandPage:async()=>raw,invokePoll:async(_child:any,events:any[])=>{const event=events[0];sent.push(event.val.control.tag);return {status:{tag:"idle"},effects:[],commandIngress:{kind:0,originalMediaAck:{loan:issued.loan,owner:0n,seq:BigInt(scenario.responseSequence),kind:issued.kind,extent:0,phase:event.val.control.tag,result:"accepted",pageIndex:null,commit:null,custody:event.val.control.tag==="custody-page"?{activationGeneration:session.generation,actionSequence:BigInt(scenario.originSequence)}:null}}}}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}};
 const effects=new ReservationTurnEffects(hub);hub.patches={driveTurnResult:async(value:any,_child:any,_current:any,publication:any,_reply:any,observe:any)=>{if(observe){observe(value.commandIngress);return 0}const routed=await effects.routeTurnEffects(value,publication);publication.frames=1;publication.hostEffects.push(...routed.hostEffects);return 0}};
 const request=createBrowserActorAppCommandRequestV1({...fixture.owner,actionSequence:scenario.responseSequence} as any,{address:{pluginId:"p",appId:"a",modeId:"edit",windowKindId:"terrain",windowInstanceId:"terrain",actionId:scenario.responseAction},arguments:{}} as any,{} as any);
 const result:any=await new ReservationActionDispatch(hub).dispatchAction(request);
 expect(result.outcome).toBe("guest-applied");expect(sent).toEqual(["custody-page","custody-ack"]);expect(session.originalMedia.verify(issued).actionSequence).toBe(scenario.originSequence);
 expect(result.pickerCustody).toEqual([{effectIndex:scenario.effectIndex,issued,origin:{activationGeneration:String(session.generation),actionSequence:scenario.originSequence,instanceId:0,documentId:issued.loan.documentId,surfaceId:fields.surface.surfaceId,appId:"a",windowKindId:"terrain",windowId:"terrain",actionId:"draw"}}]);
 const parsed=parseBrowserActorActionResultV1(result);const decoded=decodeBrowserActorHostEffectsV1(parsed.hostEffects);
 verifyBrowserActorPickerCustodyV1(parsed,decoded);
 const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json","utf8"));const ajv=new Ajv({strict:true});ajv.addSchema(schema);expect(ajv.getSchema(schema.$id+"#/definitions/result")!(result)).toBe(true);
 const wire=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...result,clientInstanceId:fixture.clientInstanceId}));expect((wire as any).pickerCustody).toEqual(result.pickerCustody);
 const change=(entry:any)=>({...result,pickerCustody:[{...result.pickerCustody[0],...entry}]});
 for(const entry of [{effectIndex:1},{origin:{...result.pickerCustody[0].origin,documentId:"foreign"}},{origin:{...result.pickerCustody[0].origin,activationGeneration:"99"}},{origin:{...result.pickerCustody[0].origin,actionSequence:3}},{issued:{...issued,loan:{...issued.loan,documentId:"foreign"}}}]) expect(()=>parseBrowserActorActionResultV1(change(entry))).toThrow();
 expect(()=>parseBrowserActorActionResultV1({...result,pickerCustody:[result.pickerCustody[0],result.pickerCustody[0]]})).toThrow();
 const wrong=change({issued:{...issued,maximumFileBytes:issued.maximumFileBytes-1}});const wrongParsed=parseBrowserActorActionResultV1(wrong);expect(()=>verifyBrowserActorPickerCustodyV1(wrongParsed,decoded)).toThrow("picker-custody.loan-mismatch");
 expect(()=>verifyBrowserActorPickerCustodyV1(parsed,[{showMessage:{message:"foreign"}}] as any)).toThrow("picker-custody.effect-mismatch");
 const liveSession:any={pluginId:"p",instanceId:"i",viewState:{},app:{id:"a",windowKinds:[]}};let published=0,current=true;
 const core:any={isCurrentEffectOwner:()=>current,spawnedWorkspacesRef:{current:{read:()=>undefined}},applyHostEffectsRef:{current:async(_effects:any,_live:any,_dirty:any,_owner:any,_unused:any,observe:any)=>{published++;observe("applied")}}};
 const shellStateRef:any={current:{pluginRuntime:{session:liveSession}}};let publish:any;
 renderToString(createElement(()=>{publish=useRequestServiceOperationState({core,shellStateRef,applyHistoryPatch:()=>true} as any).publishBrowserActorResult;return null}));
 const actor:any={entry:{session:liveSession},current:()=>current,retained:{actions:{watchClaimedDownload:()=>{}}}};
 expect(await publish(actor,parsed,{})).toBe("applied");expect(published).toBe(1);
 await expect(publish(actor,wrongParsed,{})).rejects.toThrow("picker-custody.loan-mismatch");expect(published).toBe(1);
 current=false;await expect(publish(actor,parsed,{})).rejects.toThrow("action-owner-mismatch");expect(published).toBe(1);


});


test("current exact response schema rejects an unnegotiated worker sidecar",()=>{
 const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json","utf8"));
 const result={kind:"browser-actor-action-result",...fixture.owner,actionSequence:2,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]};
 expect(parseBrowserActorActionResultV1(result).outcome).toBe("guest-applied");
 const altered={...result,pickerCustody:[]}; expect(()=>parseBrowserActorActionResultV1(altered)).toThrow();
 const ajv=new Ajv({strict:true});ajv.addSchema(schema);expect(ajv.getSchema(schema.$id+"#/definitions/result")!(altered)).toBe(false);
});
