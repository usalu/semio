import { expect, test } from "bun:test";
import { encodePackValue, packUInt } from "@semio-tech/framework/packs";
import { decodeBrowserActorHostEffectsV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";
import { SignedOriginalMediaOwner } from "../🟦️.ts";
import { PickerActionRegistry } from "../action-owner.ts";
import { SignedOriginalMediaTransfer } from "../crossing.ts";
import originFixture from "./intent-origin.json" with { type: "json" };
import loan from "../🧬️schema/🧫️fixture.json" with { type: "json" };
import { createBrowserActorAppCommandRequestV1 } from "../../../../../../../../🔨️modules/🌐️browser-bundle/🎯️action-handoff/🎛️command/🟦️.ts";
import { ReservationActionDispatch } from "../../🎯️action-dispatch/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import fixture from "../../🎯️action-dispatch/🧪️tests/🔣️.json" with { type: "json" };

test("the actual routed picker capsule does not supply an action sequence", async () => {
  const child = {}, session = { localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const publication = { kind: "ui-intent" as const, sequence: 4, frames: 0, commit: null, refusals: [], hostEffects: [], historyPatches: [] };
  const raw = { status: { tag: "idle" }, effects: [{ tag: "request-file-open", val: { req: 1n, params: { accept: "image/png", importAction: "importMedia", multiple: false, args: { tag: "some", val: encodePackValue({ originalMedia: loan }) } } } }] };
  const routed = await effects.routeTurnEffects(raw as never, publication);
  const [effect] = decodeBrowserActorHostEffectsV1(routed.hostEffects);
  expect(effect).toEqual({ requestFileOpen: { req: 1, accept: "image/png", importAction: "importMedia", multiple: false, args: { originalMedia: loan } } });
  const owner = new SignedOriginalMediaOwner(loan.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  expect(() => owner.register(loan, undefined as never)).toThrow("signed-original-media.owner-unavailable");
  owner.register(loan, publication.sequence);
  expect(owner.verify(loan).actionSequence).toBe(4);
});

test("an action turn carrying a picker does not itself register the loan", async () => {
  const child = {}, issued = { ...loan, loan: { ...loan.loan, documentId: fixture.owner.scope.documentId } };
  const media = new SignedOriginalMediaOwner(issued.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  const session = { child, mutationBarrier: new ActorMutationBarrierV1(64), pickerActions:{hasPending:()=>false}, pendingUiPatch: null, viewRefresh: null, localEffectTail: Promise.resolve(), localEffectFailure: null, lease: { fields: () => ({ scope: fixture.owner.scope, surface: { surfaceId: fixture.owner.verifiedSurfaceId, windowKindId: "terrain", appId: "a" }, package: { pluginId: "p" } }), browserActorPickerCustodyNegotiated:()=>false }, generation: BigInt(fixture.owner.activationGeneration), windowKeys: new Set(["terrain"]), renderedSurfaceRevisions: new Map([["terrain", 3]]), lastActionSequence: 0, documentBinding: {}, documentBackboneReady: true, coldApplied: {}, coldTransfer: null, artifact: { artifactBootstrap: null, artifactRebootstrapRequired: false, requiredTailFrontier: null, actorRecovery: { losses: 0, lastMountedAtMs: null, exhausted: false } } };
  const raw = { status: { tag: "idle" }, commandIngress: { kind: 4 }, effects: [{ tag: "request-file-open", val: { req: 1n, params: { accept: "image/png", importAction: "importMedia", multiple: false, args: { tag: "some", val: encodePackValue({ originalMedia: issued }) } } } }] };
  const hub: any = { session, backbone: { assertDocumentOwnerCurrent() {} }, lanes: { enqueueTurn: (fn: any) => fn(), invokeCommandPage: async () => raw }, surfaces: { refreshDocumentSurfaces: async () => {} }, retirement: { close() {} } };
  const effects = new ReservationTurnEffects(hub);
  hub.patches = { driveTurnResult: async (value: any, _child: any, _current: any, publication: any) => { const routed = await effects.routeTurnEffects(value, publication); publication.frames = 1; publication.hostEffects.push(...routed.hostEffects); return 0; } };
  const request = createBrowserActorAppCommandRequestV1({ ...fixture.owner, actionSequence: 1 } as any, { address: { pluginId: "p", appId: "a", modeId: "edit", windowKindId: "terrain", windowInstanceId: "terrain", actionId: "draw" }, arguments: {} } as any, {} as any);
  const result = await new ReservationActionDispatch(hub).dispatchAction(request);
  expect(result.outcome).toBe("guest-applied");
  expect(decodeBrowserActorHostEffectsV1(result.hostEffects)).toHaveLength(1);
  expect(() => media.verify(issued)).toThrow("signed-original-media.stale-owner");
});

test("interleaved turns cannot attribute a delayed picker to the current action",async()=>{
 const {default:fixture}=await import("./picker-interleave.json"),{default:Ajv}=await import("ajv"),child={},session={localEffectTail:Promise.resolve(),localEffectFailure:null},effects=new ReservationTurnEffects({session} as never),owner=new SignedOriginalMediaOwner(loan.loan.documentId,()=>({child,bindingGeneration:1n,closed:false}));
 expect(new Ajv().validate({type:"object",required:["version","sequences","registered"],additionalProperties:false,properties:{version:{const:1},sequences:{type:"array",minItems:2,maxItems:2,items:{type:"integer",minimum:1}},registered:{const:false}}},fixture)).toBe(true);
 const raw={status:{tag:"idle"},effects:[{tag:"request-file-open",val:{req:1n,params:{accept:"image/png",importAction:"importMedia",multiple:false,args:{tag:"some",val:encodePackValue({originalMedia:loan})}}}}]};
 for(const sequence of fixture.sequences){const publication={kind:"ui-intent" as const,sequence,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[]};const routed=await effects.routeTurnEffects(raw as never,publication);expect(decodeBrowserActorHostEffectsV1(routed.hostEffects)).toHaveLength(1);expect(()=>owner.verify(loan)).toThrow("signed-original-media.stale-owner");}
});


test("validated intent sends its own mounted action identity to the guest", async () => {
 const {default:Ajv}=await import("ajv");expect(new Ajv().validate({type:"object",additionalProperties:false,required:["activationGeneration","actionSequence"],properties:{activationGeneration:{type:"string",pattern:"^[1-9][0-9]*$"},actionSequence:{type:"integer",minimum:1,maximum:9007199254740991}}},originFixture)).toBe(true);
 const child={}, session={child,mutationBarrier:new ActorMutationBarrierV1(64),pickerActions:{hasPending:()=>false},pendingUiPatch:null,viewRefresh:null,lease:{fields:()=>({scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain"}})},generation:BigInt(originFixture.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:0,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}}};
 const seen:any[]=[];const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokePoll:async(_child:any,events:any[])=>{seen.push(events[0]);return {status:{tag:"idle"},effects:[]}}},patches:{driveTurnResult:async(_value:any,_child:any,_current:any,publication:any)=>{publication.frames=1;return 0}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}};
 const intent=encodePackValue({surface:"0:terrain",revision:packUInt(3n),node:packUInt(1n),nodeKey:"button",trigger:"activate",action:{version:packUInt(1n),scope:"app",name:"open"},args:null,input:null,seq:packUInt(7n)});
 const request={...fixture.owner,kind:"browser-actor-action",actionSequence:originFixture.actionSequence,payload:{kind:"ui-intent",bytes:Array.from(intent)}};
 const result=await new ReservationActionDispatch(hub).dispatchAction(request as never);
 expect(result).toMatchObject({outcome:"guest-applied"});
 expect(seen).toHaveLength(1);expect(seen[0].val.origin).toEqual({activationGeneration:BigInt(originFixture.activationGeneration),actionSequence:BigInt(originFixture.actionSequence)});
 expect((await new ReservationActionDispatch(hub).dispatchAction(request as never)).reason).toBe("action-owner-mismatch");expect(seen).toHaveLength(1);
});


test("negotiated app actions retain their exact independent issued sequences",async()=>{
 const child={},foreign={},fields={scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain",appId:"a"},package:{pluginId:"p"}};
 const lease={fields:()=>fields,browserActorPickerCustodyNegotiated:(candidate:object,app:string,window:string,action:string)=>candidate===child&&app==="a"&&window==="terrain"&&action==="draw"};
 const session:any={child,mutationBarrier:new ActorMutationBarrierV1(64),lease,pendingUiPatch:null,viewRefresh:null,generation:BigInt(fixture.owner.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:0,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}}};
 session.pickerActions=new PickerActionRegistry(()=>({child:session.child,activationGeneration:session.generation,closed:false}),(candidate,action)=>lease.browserActorPickerCustodyNegotiated(candidate,action.appId,action.windowKindId,action.actionId));
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokeCommandPage:async()=>({status:{tag:"idle"},commandIngress:{kind:4}})},patches:{driveTurnResult:async(_v:any,_c:any,_a:any,publication:any)=>{publication.frames=1;return 0}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}};
 const dispatch=new ReservationActionDispatch(hub);for(const sequence of [1,2]){const request=createBrowserActorAppCommandRequestV1({...fixture.owner,actionSequence:sequence} as any,{address:{pluginId:"p",appId:"a",modeId:"edit",windowKindId:"terrain",windowInstanceId:"terrain",actionId:"draw"},arguments:{}} as any,{} as any);expect((await dispatch.dispatchAction(request)).outcome).toBe("guest-applied");}
 expect(session.pickerActions.lookup(child,session.generation,1n)?.actionId).toBe("draw");expect(session.pickerActions.lookup(child,session.generation,2n)?.sequence).toBe(2);expect(session.pickerActions.lookup(foreign,session.generation,1n)).toBeNull();
});


test("negotiated dispatcher registers only after native custody page and exact ACK",async()=>{
 const child={},issued={...loan,kind:240,loan:{...loan.loan,documentId:fixture.owner.scope.documentId}},fields={scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain",appId:"a"},package:{pluginId:"p"}};
 const lease={fields:()=>fields,browserActorPickerCustodyNegotiated:(candidate:object,app:string,window:string,action:string)=>candidate===child&&app==="a"&&window==="terrain"&&action==="draw"};
 const session:any={child,mutationBarrier:new ActorMutationBarrierV1(64),lease,localEffectTail:Promise.resolve(),localEffectFailure:null,closed:false,pendingUiPatch:null,viewRefresh:null,generation:BigInt(fixture.owner.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:0,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{docAbort:{signal:{aborted:true}},artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}}};
 session.pickerActions=new PickerActionRegistry(()=>({child:session.child,activationGeneration:session.generation,closed:session.closed}),(candidate,action)=>lease.browserActorPickerCustodyNegotiated(candidate,action.appId,action.windowKindId,action.actionId));session.originalMedia=new SignedOriginalMediaOwner(issued.loan.documentId,()=>({child:session.child,bindingGeneration:1n,closed:session.closed}));
 const sent:string[]=[];const raw={status:{tag:"idle"},commandIngress:{kind:4},effects:[{tag:"request-file-open",val:{req:1n,params:{accept:"image/png",importAction:"importMedia",multiple:false,args:{tag:"some",val:encodePackValue({originalMedia:issued})}}}}]};
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokeCommandPage:async()=>raw,invokePoll:async(_child:any,events:any[])=>{const event=events[0];sent.push(event.val.control.tag);return {status:{tag:"idle"},effects:[],commandIngress:{kind:0,originalMediaAck:{loan:issued.loan,owner:0n,seq:1n,kind:issued.kind,extent:0,phase:event.val.control.tag,result:"accepted",pageIndex:null,commit:null,custody:event.val.control.tag==="custody-page"?{activationGeneration:session.generation,actionSequence:1n}:null}}}}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}};
 const effects=new ReservationTurnEffects(hub);hub.patches={driveTurnResult:async(value:any,_child:any,_current:any,publication:any,_reply:any,observe:any)=>{if(observe){observe(value.commandIngress);return 0}const routed=await effects.routeTurnEffects(value,publication);publication.frames=1;publication.hostEffects.push(...routed.hostEffects);return 0}};
 const request=createBrowserActorAppCommandRequestV1({...fixture.owner,actionSequence:1} as any,{address:{pluginId:"p",appId:"a",modeId:"edit",windowKindId:"terrain",windowInstanceId:"terrain",actionId:"draw"},arguments:{}} as any,{} as any);
 const sample=await effects.routeTurnEffects(raw,{kind:"app-command",sequence:1,frames:0,commit:null,refusals:[],hostEffects:[],historyPatches:[]});const item=decodeBrowserActorHostEffectsV1(sample.hostEffects)[0];expect(item).toHaveProperty("requestFileOpen");
 const result=await new ReservationActionDispatch(hub).dispatchAction(request);expect(sent).toEqual(["custody-page","custody-ack"]);expect(result).toMatchObject({outcome:"guest-applied"});expect(session.originalMedia.verify(issued).actionSequence).toBe(1);expect(session.pickerActions.lookup(child,session.generation,1n)).toBeNull();
});


test("the live dispatcher crosses signed media begin, page and complete under the registered owner",async()=>{
 const child={},issued={...loan,kind:240,loan:{...loan.loan,documentId:fixture.owner.scope.documentId}},fields={scope:fixture.owner.scope,surface:{surfaceId:fixture.owner.verifiedSurfaceId,windowKindId:"terrain",appId:"a"},package:{pluginId:"p"}};
 const session:any={child,mutationBarrier:new ActorMutationBarrierV1(64),closed:false,lease:{fields:()=>fields},pendingUiPatch:null,viewRefresh:null,generation:BigInt(fixture.owner.activationGeneration),windowKeys:new Set(["terrain"]),renderedSurfaceRevisions:new Map([["terrain",3]]),lastActionSequence:1,documentBinding:{},documentBackboneReady:true,coldApplied:{},coldTransfer:null,artifact:{artifactBootstrap:null,artifactRebootstrapRequired:false,requiredTailFrontier:null,actorRecovery:{losses:0,lastMountedAtMs:null,exhausted:false}}};
 session.originalMedia=new SignedOriginalMediaOwner(issued.loan.documentId,()=>({child:session.child,bindingGeneration:1n,closed:session.closed}));session.originalMedia.register(issued,1);session.originalMediaTransfer=new SignedOriginalMediaTransfer(session.originalMedia);
 const phases:string[]=[];const ack=(phase:string,index:number|null)=>({status:{tag:"idle"},effects:[],commandIngress:{kind:0,originalMediaAck:{loan:issued.loan,owner:0n,seq:1n,kind:240,extent:3,phase,pageIndex:index,result:"accepted",commit:null}}});
 const hub:any={session,backbone:{assertDocumentOwnerCurrent(){}},lanes:{enqueueTurn:(f:any)=>f(),invokePoll:async(_c:any,events:any[])=>{const phase=events[0].val.control.tag;phases.push(phase);return ack(phase,null)},invokeCommandPage:async(_c:any,page:any)=>{phases.push("page");return ack("page",page.cursor.pageIndex)}},patches:{driveTurnResult:async(value:any,_c:any,_a:any,_p:any,_r:any,observe:any)=>{observe(value.commandIngress);return 0}},surfaces:{refreshDocumentSurfaces:async()=>{}},retirement:{close(){}}};
 const dispatch=new ReservationActionDispatch(hub);let sequence=2;for(const frame of [{phase:"begin",extent:3,name:"a.png",mediaType:"image/png"},{phase:"page",index:0,bytes:[1,2,3]},{phase:"complete"}] as const){const result=await dispatch.dispatchAction({...fixture.owner,kind:"browser-actor-action",actionSequence:sequence++,payload:{kind:"original-media",issued,frame}} as any);expect(result.originalMediaReceipt?.result).toBe("accepted")}
 expect(phases).toEqual(["begin","page","complete"]);expect(()=>session.originalMedia.verify(issued)).toThrow("signed-original-media.stale-owner");
});
