import {setWorkerPostTestSink} from "../../../../🧾️document-state/🟦️.ts";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import law from "./🔣️.json" with {type:"json"};
import {decodeWitnessPageAckV1,encodeWitnessPageAckV1} from "@semio-tech/framework-actor/wire-turn";
import {decodeWitnessAbandonRequest,decodeWitnessAbandonAccepted,decodeWitnessAbandonRelease,encodeWitnessAbandonResponse,encodeWitnessAbandonSettled} from "@semio-tech/framework-actor/wire-turn";
import {ReservationSession} from "../../../🗃️state/🟦️.ts";
import {ReservationWitnessControlTransport} from "../🟦️.ts";
import {ReservationTurnEffects} from "../../../📤️turn-effects/🟦️.ts";
const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:25 as const,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:1};
const request={...owner,kind:"browser-actor-action" as const,payload:{kind:"app-command" as const,bytes:[1]}};
const result={...owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[],started:{operationId:"17",generation:"4"}};
const page={lane:17,token:{receiver:0,operation:17n,generation:99n,sequence:2,attempt:1},payload:new TextEncoder().encode(JSON.stringify({version:1,kind:"fragment",operationId:"17",generation:"4",index:0,bytes:[1]})),acknowledgement:{kind:"message" as const,payload:{source:{tag:"shell" as const,val:0},payload:[1,2,3]}}};
async function setup(negotiated=true,cancelled=true,posted=true){let approved=negotiated;const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),assertBrowserActorCurrent:()=>{},browserActorCommitWitnessNegotiated:()=>approved};let retired=0;const session=new ReservationSession({openClientInstanceId:"client"} as any,lease as any,{} as any,()=>{retired++;},()=>1n),child={};session.child=child as any;const r=session.witnessReceivers(),escrow=session.witnessEscrow();r.reserve(request,child);escrow.hold(child,page);r.start(result,child);if(posted){session.markWitnessReplyPosted(result);await r.offer(owner,child,result.started,page,async()=>true,true);}if(cancelled)r.cancel(owner);const sent:Uint8Array[]=[];let respond:(bytes:Uint8Array)=>Uint8Array|null=()=>null;const hub:any={session,originals:{handle:async()=>null},uploads:{handle:async()=>null},backbone:{assertDocumentOwnerCurrent:()=>{}},lanes:{enqueueTurn:async(fn:()=>Promise<unknown>)=>fn(),invokePoll:async(_child:unknown,events:any[])=>{const event=events[0];expect(event.tag).toBe("message");expect(event.val.source).toEqual({tag:"shell",val:0});const bytes=Uint8Array.from(event.val.payload);sent.push(bytes);return respond(bytes);}}};const effects=new ReservationTurnEffects(hub);hub.patches={driveTurnResult:async(value:Uint8Array|null,_child:unknown,assertCurrent:()=>void,_publication:unknown,receive:(bytes:Uint8Array)=>boolean)=>{assertCurrent();const effectsValue=value?[{tag:"send-message",val:{target:{tag:"shell",val:0},payload:value}}]:[];await effects.routeTurnEffects({status:{tag:"idle"},effects:effectsValue} as any,"ordinary",receive);return 0;}};const transport=new ReservationWitnessControlTransport(hub);return {session,child,r,transport,sent,retirements:()=>retired,setResponse:(fn:typeof respond)=>{respond=fn;},setApproved:(value:boolean)=>{approved=value;}};}
test("unnegotiated or foreign child never invokes the guest",async()=>{const f=await setup(false);expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();expect(await f.transport.step(owner,{} as any,"request")).toBeNull();expect(f.sent).toHaveLength(0);f.session.abort.abort();});
test("real poll-shaped route retries request and acceptance until exact settled",async()=>{const f=await setup();expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();const initial=f.sent[0]!,req=decodeWitnessAbandonRequest(initial)!;f.setResponse(bytes=>{const request=decodeWitnessAbandonRequest(bytes);return request?encodeWitnessAbandonResponse("pending",request.action,request.key):null;});expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();expect(f.sent[1]).toEqual(initial);f.setResponse(()=>null);expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();const accepted=f.sent[2]!,parsed=decodeWitnessAbandonAccepted(accepted)!;expect(parsed.key).toEqual(req.key);expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();expect(f.sent[3]).toEqual(accepted);f.setResponse(bytes=>{const a=decodeWitnessAbandonAccepted(bytes);return a?encodeWitnessAbandonSettled(a.tag,a.action,a.key):null;});expect((await f.transport.step(owner,f.child as any,"request"))?.status).toBe("pending");f.setResponse(()=>null);expect(await f.transport.release(f.child as any)).toBe(true);expect(decodeWitnessAbandonRelease(f.sent.at(-1)!)?.key).toEqual(req.key);const classify=(bytes:Uint8Array)=>decodeWitnessAbandonRequest(bytes)?"request":decodeWitnessAbandonAccepted(bytes)?"accepted":decodeWitnessAbandonRelease(bytes)?"release":"unknown";expect(f.sent.map(classify)).toEqual(law.frames);f.session.abort.abort();});
test("foreign control response cannot advance exact owner",async()=>{const f=await setup();f.setResponse(bytes=>{const req=decodeWitnessAbandonRequest(bytes)!;return encodeWitnessAbandonResponse("pending",req.action,{...req.key,requestId:"999"});});await expect(f.transport.step(owner,f.child as any,"request")).rejects.toThrow();expect(f.r.retirementIdentity(owner,f.child)).not.toBeNull();f.session.abort.abort();});

test("neutral transport fixture has independent schema controls",()=>{const check=new Ajv({strict:false}).compile(schema);expect(check(law)).toBe(true);expect(check({...law,frames:["unknown"]})).toBe(false);expect(check({...law,extra:true})).toBe(false);expect(check({...law,delivery:["request","offer","accepted","release"]})).toBe(false);});
test("negotiation loss during poll prevents a result from settling",async()=>{const f=await setup();f.setResponse(bytes=>{const req=decodeWitnessAbandonRequest(bytes)!;f.setApproved(false);return encodeWitnessAbandonResponse("pending",req.action,req.key);});await expect(f.transport.step(owner,f.child as any,"request")).rejects.toThrow();expect(f.r.retirementIdentity(owner,f.child)).not.toBeNull();f.session.abort.abort();});

test("negotiated actor without a retained subscriber sends nothing",async()=>{const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),assertBrowserActorCurrent:()=>{},browserActorCommitWitnessNegotiated:()=>true};const session=new ReservationSession({openClientInstanceId:"client"} as any,lease as any,{} as any,()=>{},()=>1n),child={};session.child=child as any;let polls=0;const hub={session,backbone:{assertDocumentOwnerCurrent:()=>{}},lanes:{enqueueTurn:async(fn:()=>Promise<unknown>)=>fn(),invokePoll:async()=>{polls++;}},patches:{}};const transport=new ReservationWitnessControlTransport(hub as any);expect(await transport.step(owner,child as any,"request")).toBeNull();expect(polls).toBe(0);expect(()=>session.witnessControl()).toThrow();session.abort.abort();});

test("late settled replay cannot settle a later request or overtake its control slot",async()=>{const f=await setup();let prior:Uint8Array|null=null;f.setResponse(bytes=>{const req=decodeWitnessAbandonRequest(bytes);if(req)return encodeWitnessAbandonResponse("pending",req.action,req.key);const accepted=decodeWitnessAbandonAccepted(bytes);if(accepted){prior=encodeWitnessAbandonSettled(accepted.tag,accepted.action,accepted.key);return prior;}return null;});expect(await f.transport.step(owner,f.child as any,"request")).toBeNull();expect((await f.transport.step(owner,f.child as any,"request"))?.status).toBe("pending");f.setResponse(()=>prior);expect(await f.transport.step(owner,f.child as any,"poll")).toBeNull();const before=f.sent.length;expect(await f.transport.release(f.child as any)).toBe(false);expect(f.sent.length).toBe(before);f.setResponse(bytes=>{const req=decodeWitnessAbandonRequest(bytes);return req?encodeWitnessAbandonResponse("ready",req.action,req.key):null;});expect(await f.transport.step(owner,f.child as any,"poll")).toBeNull();f.setResponse(bytes=>{const accepted=decodeWitnessAbandonAccepted(bytes);return accepted?encodeWitnessAbandonSettled(accepted.tag,accepted.action,accepted.key):null;});expect((await f.transport.step(owner,f.child as any,"poll"))?.status).toBe("ready");f.session.abort.abort();});

test("positive ACK settles only the exact guest receipt",async()=>{
 const f=await setup(true,false),child=f.child as any;
 try{
  expect(await f.transport.acknowledgePage(owner,{} as any)).toBeNull();
  expect(await f.transport.acknowledgePage(owner,child)).toBeNull();
  const initial=f.sent.at(-1)!;
  expect(decodeWitnessPageAckV1(initial)).toMatchObject({phase:"request",receiver:0,operationId:"17",tokenGeneration:"99",admissionGeneration:"4"});
  f.setResponse(bytes=>encodeWitnessPageAckV1({...decodeWitnessPageAckV1(bytes)!,phase:"result",outcome:"applied"}));
  expect(await f.transport.acknowledgePage(owner,child)).toBeNull();
  expect(f.sent.at(-1)).toEqual(initial);
  expect(f.r.pendingIdentity(owner,child)).not.toBeNull();
  f.setResponse(bytes=>encodeWitnessPageAckV1({...decodeWitnessPageAckV1(bytes)!,phase:"settled",outcome:"applied",requestId:"999"}));
  await expect(f.transport.acknowledgePage(owner,child)).rejects.toThrow("foreign settlement");
  expect(f.r.pendingIdentity(owner,child)).not.toBeNull();
  f.setResponse(bytes=>encodeWitnessPageAckV1({...decodeWitnessPageAckV1(bytes)!,phase:"settled",outcome:"applied"}));
  expect((await f.transport.acknowledgePage(owner,child))?.outcome).toBe("applied");
  expect(f.r.pendingIdentity(owner,child)).toBeNull();
  expect(f.session.witnessEscrow().peek(owner,child)).toBeNull();
  f.setResponse(()=>null);
  expect(await f.transport.releasePageReceipt(owner,child)).toBe(true);
  expect(decodeWitnessPageAckV1(f.sent.at(-1)!)?.phase).toBe("release");
 }finally{f.session.abort.abort();}
});

test("actor delivery waits for the posted birth and worker acceptance before the exact paid ACK",async()=>{
 const f=await setup(true,false,false),child=f.child as any;
 const {WitnessPageDelivery}=await import("../../📬️delivery/🟦️.ts");
 const delivery=new WitnessPageDelivery(f.session,f.transport);
 f.session.setWitnessDeliveryWake(()=>delivery.wake());
 const observed:string[]=[];
 let released!:()=>void;
 const done=new Promise<void>(resolve=>{released=resolve;});
 setWorkerPostTestSink(value=>{
  if(value.kind!=="browser-actor-witness-offer")return;
  observed.push("offer");
  expect(f.session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:value.clientInstanceId,owner:value.owner,offerId:value.offerId,accepted:true})).toBe(true);
 });
 f.setResponse(bytes=>{
  const frame=decodeWitnessPageAckV1(bytes)!;
  observed.push(frame.phase);
  if(frame.phase==="request")return encodeWitnessPageAckV1({...frame,phase:"result",outcome:"applied"});
  if(frame.phase==="accepted")return encodeWitnessPageAckV1({...frame,phase:"settled",outcome:"applied"});
  if(frame.phase==="release")released();
  return null;
 });
 try{
  delivery.wake();
  await Bun.sleep(10);
  expect(observed).toEqual([]);
  expect(f.session.markWitnessReplyPosted(result)).toBe(true);
  await done;
  expect(observed).toEqual(law.delivery);
  expect(f.r.pendingIdentity(owner,child)).toBeNull();
 }finally{setWorkerPostTestSink(null);f.session.abort.abort();}
},1000);

test("cancellation after guest settlement keeps the document available for paid retirement",async()=>{
 const f=await setup(true,false,false),child=f.child as any;
 const {WitnessPageDelivery}=await import("../../📬️delivery/🟦️.ts");
 const delivery=new WitnessPageDelivery(f.session,f.transport);
 f.session.setWitnessDeliveryWake(()=>delivery.wake());
 f.r.markDispatched(owner,child);
 const acknowledge=f.transport.acknowledgePage.bind(f.transport);
 f.transport.acknowledgePage=async(...args)=>{
  const settled=await acknowledge(...args);
  if(settled){f.session.cancelWitnessReceiver(owner);f.transport.cancelPageReceipt(owner);}
  return settled;
 };
 let attempted!:()=>void;
 const done=new Promise<void>(resolve=>{attempted=resolve;});
 const release=f.transport.releasePageReceipt.bind(f.transport);
 f.transport.releasePageReceipt=async(...args)=>{try{return await release(...args);}finally{attempted();}};
 setWorkerPostTestSink(value=>{
  if(value.kind==="browser-actor-witness-offer")f.session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:value.clientInstanceId,owner:value.owner,offerId:value.offerId,accepted:true});
 });
 f.setResponse(bytes=>{
  const frame=decodeWitnessPageAckV1(bytes)!;
  if(frame.phase==="request")return encodeWitnessPageAckV1({...frame,phase:"result",outcome:"applied"});
  if(frame.phase==="accepted")return encodeWitnessPageAckV1({...frame,phase:"settled",outcome:"applied"});
  return null;
 });
 try{
  expect(f.session.markWitnessReplyPosted(result)).toBe(true);
  await done;
  await Bun.sleep(0);
  expect(f.session.witnessRetirementIdentity(owner,child)?.birth).toEqual(result.started);
  expect(f.retirements()).toBe(0);
 }finally{setWorkerPostTestSink(null);f.session.abort.abort();}
},1000);
