import {TYPED_OPERATION_LANE_COMMIT_WITNESS} from "@semio-tech/framework-actor/wire-turn";
import {BrowserActorActionMailboxV1} from "@semio-tech/framework/browser-bundle/action-handoff/requests";
import {setWorkerPostTestSink} from "../../../🧾️document-state/🟦️.ts";
import witnessFixture from "../../../../../🔌️plugin/👷️job/🧾️commit-witness/🧪️tests/🔣️.json" with {type:"json"};
import {WorkerWitnessExchangeV1} from "../🔀️exchange/🟦️.ts";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest,encodeBackboneWorkerResponse,decodeBackboneWorkerResponse} from "@semio-tech/framework/backbone";
import {acceptWitnessOfferV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import laws from "./🔣️.json" with {type:"json"};
import {ReservationSession} from "../../🗃️state/🟦️.ts";
import {DocumentBrowserActorReservation} from "../../🟦️.ts";
import {WorkerWitnessReceiversV1} from "../🟦️.ts";
const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:25 as const,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:1};
const request={...owner,kind:"browser-actor-action" as const,payload:{kind:"app-command" as const,bytes:[1]}};

test("reservation facade settles and cancels only exact witness custody",async()=>{
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),retirement:new AbortController().signal};
 const reservation=new DocumentBrowserActorReservation({openClientInstanceId:"client",docAbort:new AbortController()} as any,lease as any,{} as any);
 const session=(reservation as any).hub.session as ReservationSession,child={};session.child=child as any;
 const r=session.witnessReceivers();r.reserve(request,child);expect(r.start(result,child)).toBe(true);
 expect(reservation.markWitnessReplyPosted({...result,actionSequence:2})).toBe(false);expect(reservation.markWitnessReplyPosted(result)).toBe(true);
 let offer:any;const pending=r.offer(owner,child,result.started,page,bytes=>session.witnessExchange().offer("client",owner,bytes,message=>{offer=message;}));
 expect(reservation.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:"foreign",owner,offerId:offer.offerId,accepted:true})).toBe(false);
 reservation.cancelWitnessReceiver({...owner,instanceId:1});expect(r.has(owner,child)).toBe(true);
 reservation.cancelWitnessReceiver(owner);expect(await pending).toBeNull();
 expect(reservation.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:"client",owner,offerId:offer.offerId,accepted:true})).toBe(false);session.abort.abort();
});
const result={...owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[],started:{operationId:"17",generation:"4"}};
const page={token:{receiver:0,operation:17n,generation:99n,sequence:2,attempt:1},lane:TYPED_OPERATION_LANE_COMMIT_WITNESS,payload:new Uint8Array([5]),acknowledgement:{kind:"message" as const,payload:{source:{tag:"shell" as const,val:0},payload:[1,2,3]}}};
test("real reservation hub schedules retirement only for the exact cancelled child",async()=>{
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),retirement:new AbortController().signal};
 const reservation=new DocumentBrowserActorReservation({openClientInstanceId:"client",docAbort:new AbortController()} as any,lease as any,{} as any),hub=(reservation as any).hub,session=hub.session as ReservationSession,child={};session.child=child as any;
 const r=session.witnessReceivers();r.reserve(request,child);expect(r.markDispatched(owner,child)).toBe(true);expect(r.start(result,child)).toBe(true);
 let called!:(value:unknown)=>void;const crossed=new Promise(resolve=>{called=resolve;});hub.witnessTransport.step=async (...args:unknown[])=>{called(args);return {status:"rejected"};};
 reservation.cancelWitnessReceiver({...owner,instanceId:1});expect(r.has(owner,child)).toBe(true);
 reservation.cancelWitnessReceiver(owner);expect(await crossed).toEqual([request,child,"request"]);expect(r.retirementIdentity(owner,child)?.birth).toEqual(result.started);session.abort.abort();
},1000);
test("neutral worker receiver fixture has independent schema oracle",()=>{const check=new Ajv({strict:false}).compile(schema);for(const row of laws)expect(check(row)).toBe(true);expect(check({...laws[0],x:1})).toBe(false);});
test("only accepted page returns the exact token acknowledgement",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start({...result,actionSequence:2},child)).toBe(false);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);expect(await r.offer(owner,child,{operationId:"17",generation:"5"},page,async()=>true)).toBeNull();expect(await r.offer(owner,{},result.started,page,async()=>true)).toBeNull();expect(await r.offer(owner,child,result.started,page,async()=>false)).toBeNull();expect(await r.offer(owner,child,result.started,page,async()=>true)).toEqual(page.acknowledgement);expect(()=>r.reserve({...request,actionSequence:2},child)).toThrow();r.close();});
test("disconnect wins an in-flight browser acceptance",async()=>{let finish!:(v:boolean)=>void;const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);const offered=r.offer(owner,child,result.started,page,()=>new Promise(resolve=>{finish=resolve;}));r.close();finish(true);expect(await offered).toBeNull();expect(()=>r.reserve({...request,actionSequence:2},child)).toThrow();});

test("actual worker session abort retires pending receiver before ACK",async()=>{
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]})};
 const session=new ReservationSession({} as any,lease as any,{} as any,()=>{},()=>1n);const r=session.witnessReceivers(),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);
 let finish!:(v:boolean)=>void;const offered=r.offer(owner,child,result.started,page,()=>new Promise(resolve=>{finish=resolve;}));session.abort.abort();finish(true);expect(await offered).toBeNull();expect(()=>session.witnessReceivers()).toThrow();
});
test("confirmed transport token cannot be replayed and terminal closes after its ACK",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);expect(await r.offer(owner,child,result.started,page,async()=>true)).toEqual(page.acknowledgement);expect(await r.acknowledge(owner,child,result.started,page.token,async()=>true)).toBe(true);expect(await r.offer(owner,child,result.started,page,async()=>true)).toBeNull();const next={...page,token:{...page.token,sequence:3}};expect(await r.offer(owner,child,result.started,next,async()=>true,true)).toEqual(next.acknowledgement);expect(await r.offer(owner,child,result.started,{...next,token:{...next.token,sequence:4}},async()=>true)).toBeNull();expect(await r.acknowledge(owner,child,result.started,next.token,async()=>true)).toBe(true);expect(await r.offer(owner,child,result.started,{...next,token:{...next.token,sequence:4}},async()=>true)).toBeNull();});

test("timeout abandons local receiver and refuses late acceptance",async()=>{let finish!:(v:boolean)=>void;const r=new WorkerWitnessReceiversV1(1,5),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);const offered=r.offer(owner,child,result.started,page,()=>new Promise(resolve=>{finish=resolve;}));await new Promise(resolve=>setTimeout(resolve,15));finish(true);expect(await offered).toBeNull();r.close();});

test("worker port answers only exact live actor offers across the real wire codec",async()=>{
 const exchange=new WorkerWitnessExchangeV1(1),offered:unknown[]=[];const bytes=new TextEncoder().encode(JSON.stringify({kind:"fragment",operationId:"17",generation:"4"}));
 const pending=exchange.offer("client",owner,bytes,message=>offered.push(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(message))));const offer=offered[0] as any;
 expect(exchange.answer({kind:"browser-actor-witness-answer",clientInstanceId:"foreign",owner,offerId:offer.offerId,accepted:true})).toBe(false);
 const accepted=await acceptWitnessOfferV1(offer,{receiveCommitWitnessFragment:(actual,value)=>actual.actionSequence===1&&(value as any).generation==="4",receiveCommitWitnessTerminal:async()=>false});
 const answer=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({kind:"browser-actor-witness-answer",clientInstanceId:"client",owner,offerId:offer.offerId,accepted}));expect(exchange.answer(answer)).toBe(true);expect(await pending).toBe(true);expect(exchange.answer(answer)).toBe(false);exchange.close();
});
test("worker port disconnect resolves outstanding offers as refused",async()=>{const exchange=new WorkerWitnessExchangeV1(1);const pending=exchange.offer("client",owner,new Uint8Array([123,125]),()=>{});exchange.close();expect(await pending).toBe(false);});

test("actual mailbox and worker session exchange a committed fragment before ACK",async()=>{
 let held!:ReturnType<BrowserActorActionMailboxV1["reserveCommitWitness"]>,issued:any;
 const mailbox=new BrowserActorActionMailboxV1(request=>{issued=request;held=mailbox.reserveCommitWitness(request);});
 const action=mailbox.dispatchCommand(owner as any,{address:{commandId:"c",owner:{plugin:"p"}},arguments:{}} as any,{} as any);const {payload,...actual}=issued;expect(mailbox.settle({...actual,...result})).toBe(true);await action;
 const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),assertBrowserActorCurrent:()=>{}};const session=new ReservationSession({openClientInstanceId:"client"} as any,lease as any,{} as any,()=>{},()=>1n);const child={};session.child=child as any;session.witnessReceivers().reserve(issued,child);expect(session.witnessReceivers().start(result,child)).toBe(true);expect(session.markWitnessReplyPosted(result)).toBe(true);
 setWorkerPostTestSink(message=>{if(message.kind!=="browser-actor-witness-offer")return;void acceptWitnessOfferV1(message,mailbox).then(accepted=>session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:message.clientInstanceId,owner:message.owner,offerId:message.offerId,accepted}));});
 try{const [fragment,terminal]=witnessFixture.valid;const first={...page,payload:new TextEncoder().encode(JSON.stringify(fragment))};expect(await session.offerWitnessPage(owner,child,result.started,first)).toEqual(page.acknowledgement);expect(await session.witnessReceivers().acknowledge(owner,child,result.started,first.token,async()=>true)).toBe(true);const last={...page,token:{...page.token,sequence:3},payload:new TextEncoder().encode(JSON.stringify(terminal))};expect(await session.offerWitnessPage(owner,child,result.started,last,true)).toEqual(page.acknowledgement);expect(await session.witnessReceivers().acknowledge(owner,child,result.started,last.token,async()=>true)).toBe(true);expect((await held.result).items).toHaveLength(1);}finally{setWorkerPostTestSink(null);session.abort.abort();mailbox.close("done");}
});

test("exact cancellation crosses the worker codec and stops pending acceptance before ACK",async()=>{const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]})};const session=new ReservationSession({openClientInstanceId:"client"} as any,lease as any,{} as any,()=>{},()=>1n);const child={};session.child=child as any;const r=session.witnessReceivers();r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);let offered:any;const pending=r.offer(owner,child,result.started,page,bytes=>session.witnessExchange().offer("client",owner,bytes,message=>{offered=message;}));session.cancelWitnessReceiver({...owner,instanceId:1});expect(session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:"foreign",owner,offerId:offered.offerId,accepted:true})).toBe(false);const cancel=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({kind:"browser-actor-witness-cancel",clientInstanceId:"client",owner}));expect(cancel.kind).toBe("browser-actor-witness-cancel");if(cancel.kind!=="browser-actor-witness-cancel")throw Error("wrong cancel");session.cancelWitnessReceiver(cancel.owner);expect(await pending).toBeNull();expect(session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:"client",owner,offerId:offered.offerId,accepted:true})).toBe(false);session.abort.abort();});

test("worker refuses an accepted page after actor authority changes",async()=>{let live=true;const lease={fields:()=>({scope:{spaceId:"s",documentId:"d"},surface:{windowKindId:"w"}}),renderSurfaces:()=>({windows:[],panels:[]}),assertBrowserActorCurrent:()=>{if(!live)throw Error("retired");}};const artifact={openClientInstanceId:"client"};const session=new ReservationSession(artifact as any,lease as any,{} as any,()=>{},()=>1n);const child={};session.child=child as any;session.witnessReceivers().reserve(request,child);expect(session.witnessReceivers().start(result,child)).toBe(true);expect(session.markWitnessReplyPosted(result)).toBe(true);let offered:any;setWorkerPostTestSink(message=>{offered=message;});try{const pending=session.offerWitnessPage(owner,child,result.started,page);live=false;expect(session.settleWitnessAnswer({kind:"browser-actor-witness-answer",clientInstanceId:"client",owner,offerId:offered.offerId,accepted:true})).toBe(true);expect(await pending).toBeNull();}finally{setWorkerPostTestSink(null);session.abort.abort();}});

test("accepted terminal survives failed exact guest ACK and retries without browser replay",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);let accepts=0;const accept=async()=>{accepts++;return true;};expect(await r.offer(owner,child,result.started,page,accept,true)).toEqual(page.acknowledgement);expect(await r.acknowledge(owner,child,result.started,page.token,async()=>false)).toBe(false);expect(await r.offer(owner,child,result.started,{...page,payload:new Uint8Array([9])},accept,true)).toBeNull();expect(await r.offer(owner,child,result.started,page,accept,false)).toBeNull();expect(await r.offer(owner,child,result.started,page,accept,true)).toEqual(page.acknowledgement);expect(accepts).toBe(1);expect(await r.acknowledge(owner,child,result.started,{...page.token,attempt:2},async()=>true)).toBe(false);expect(await r.acknowledge(owner,child,result.started,page.token,async ack=>{expect(ack).toEqual(page.acknowledgement);return true;})).toBe(true);expect(await r.offer(owner,child,result.started,page,accept,true)).toBeNull();r.close();});
test("cancellation wins a pending guest ACK confirmation",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);await r.offer(owner,child,result.started,page,async()=>true,true);let finish!:(v:boolean)=>void;const pending=r.acknowledge(owner,child,result.started,page.token,()=>new Promise(resolve=>{finish=resolve;}));r.cancel({...owner,instanceId:1});r.cancel(owner);finish(true);expect(await pending).toBe(false);r.close();});

test("cancelled accepted page retains exact identity for funded guest retirement",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);await r.offer(owner,child,result.started,page,async()=>true,true);r.cancel(owner);expect(r.has(owner,child)).toBe(false);expect(r.retirementIdentity({...owner,instanceId:1},child)).toBeNull();expect(r.retirementIdentity(owner,{})).toBeNull();expect(r.retirementIdentity(owner,child)).toEqual({birth:result.started,token:page.token});expect(await r.acknowledge(owner,child,result.started,page.token,async()=>true)).toBe(false);r.close();expect(r.retirementIdentity(owner,child)).toEqual({birth:result.started,token:page.token});});

test("neutral failure and retry laws drive guest ACK settlement",async()=>{for(const law of laws.filter(row=>row.steps.includes("guest-ack-failed"))){const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);let accepts=0;const accept=async()=>{accepts++;return true;};await r.offer(owner,child,result.started,page,accept,true);expect(await r.acknowledge(owner,child,result.started,page.token,async()=>false)).toBe(false);if(law.steps.includes("disconnect"))r.cancel(owner);const retry=await r.offer(owner,child,result.started,page,accept,true);const confirmed=retry!==null&&await r.acknowledge(owner,child,result.started,page.token,async()=>true);expect(confirmed).toBe(law.ack);expect(accepts).toBe(1);r.close();}});

test("pre-dispatch cancellation suppresses demand and releases its reservation",()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);r.cancel(owner);expect(r.markDispatched(owner,child)).toBe(false);expect(r.start(result,child)).toBe(false);expect(r.retirementIdentity(owner,child)).toBeNull();expect(()=>r.reserve({...request,actionSequence:2},child)).not.toThrow();r.close();});
test("dispatched cancellation binds the eventual exact started receipt for guest retirement",()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);expect(r.markDispatched(owner,child)).toBe(true);r.cancel(owner);expect(r.has(owner,child)).toBe(false);expect(r.retirementIdentity(owner,child)).toBeNull();expect(r.start({...result,actionSequence:2},child)).toBe(false);expect(r.start(result,child)).toBe(true);expect(r.retirementIdentity(owner,child)).toEqual({birth:result.started,token:null});expect(()=>r.reserve({...request,actionSequence:2},child)).toThrow();r.close();});
test("dispatched timeout and unconfirmed fault retain bounded custody without inventing birth",async()=>{const r=new WorkerWitnessReceiversV1(1,5),child={};r.reserve(request,child);expect(r.markDispatched(owner,child)).toBe(true);await new Promise(resolve=>setTimeout(resolve,15));expect(r.has(owner,child)).toBe(false);expect(r.start({...result,outcome:"rejected",reason:"action-state-unconfirmed",started:undefined},child)).toBe(true);expect(r.retirementIdentity(owner,child)).toBeNull();expect(()=>r.reserve({...request,actionSequence:2},child)).toThrow();r.close();});

test("issued cancellation wins in-flight browser acceptance without releasing guest custody",async()=>{const r=new WorkerWitnessReceiversV1(1),child={};r.reserve(request,child);r.markDispatched(owner,child);expect(r.start(result,child)).toBe(true);expect(r.markPosted(result,child)).toBe(true);let finish!:(v:boolean)=>void;const offered=r.offer(owner,child,result.started,page,()=>new Promise(resolve=>{finish=resolve;}));r.cancel(owner);finish(true);expect(await offered).toBeNull();expect(r.retirementIdentity(owner,child)).toEqual({birth:result.started,token:null});expect(r.retireSettled(owner,child,{...result.started,generation:"999"},null)).toBe(false);expect(r.retireSettled(owner,child,result.started,null)).toBe(true);expect(()=>r.reserve({...request,actionSequence:2},child)).not.toThrow();r.close();});

test("only the posted action may receive its exact witness lane and receiver", async () => {
 const receivers = new WorkerWitnessReceiversV1(1), child = {};
 const witness = page;
 let offers = 0;
 const accept = async () => { offers += 1; return true; };
 receivers.reserve(request, child);
 expect(receivers.start(result, child)).toBe(true);
 try {
  expect(await receivers.offer(owner, child, result.started, witness, accept)).toBeNull();
  expect(receivers.markPosted(result, child)).toBe(true);
  expect(await receivers.offer(owner, child, result.started, { ...witness, lane: 9 }, accept)).toBeNull();
  expect(await receivers.offer(owner, child, result.started, { ...witness, token: { ...witness.token, receiver: 1 } }, accept)).toBeNull();
  expect(offers).toBe(0);
  expect(await receivers.offer(owner, child, result.started, witness, accept)).toEqual(witness.acknowledgement);
  expect(offers).toBe(1);
 } finally { receivers.close(); }
});

test("a second action claiming the birth prevents guest ACK confirmation", async () => {
 const receivers = new WorkerWitnessReceiversV1(2), child = {};
 let confirmations = 0;
 receivers.reserve(request, child);
 expect(receivers.start(result, child)).toBe(true);
 expect(receivers.markPosted(result, child)).toBe(true);
 try {
  expect(await receivers.offer(owner, child, result.started, page, async () => true)).toEqual(page.acknowledgement);
  const collided = { ...result, actionSequence: 2 };
  receivers.reserve({ ...request, actionSequence: 2 }, child);
  expect(receivers.start(collided, child)).toBe(true);
  expect(receivers.markPosted(collided, child)).toBe(true);
  expect(await receivers.acknowledge(owner, child, result.started, page.token, async () => { confirmations += 1; return true; })).toBe(false);
  expect(confirmations).toBe(0);
 } finally { receivers.close(); }
});
