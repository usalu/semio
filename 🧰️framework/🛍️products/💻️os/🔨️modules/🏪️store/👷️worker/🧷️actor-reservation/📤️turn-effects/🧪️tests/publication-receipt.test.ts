import {Database} from "bun:sqlite";
import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION} from "@semio-tech/framework/browser-bundle/action-handoff";
import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {readFileSync} from "node:fs";
import {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest} from "@semio-tech/framework/backbone";
import {ActorPublicationReceiptsV1} from "../publication-receipts.ts";
import {ActorMutationBarrierV1} from "../../🛑️mutation-barrier/🟦️.ts";
import fixture from "./publication-receipt.json";
const receipt=(status:"applied"|"unavailable")=>({kind:"browser-actor-publication-receipt" as const,...fixture.owner,status});
test("exact publication receipt roundtrips and rejects foreign fields and statuses",()=>{
 for(const status of fixture.statuses){const row=receipt(status as any);expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(row as any))).toEqual(row);}
 for(const bad of [{...receipt("applied"),appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION-1},{...receipt("applied"),status:"unknown"},{...receipt("applied"),clientInstanceId:"invalid"},{...receipt("applied"),extra:1}])expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(bad as any))).toThrow();
});
test("exact client and actor result must be posted and applied before releasing the hold",async()=>{
 const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,child=root.hold(),registry=new ActorPublicationReceiptsV1(8),actor={};registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,child);root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});
 expect(registry.receive({},receipt("applied"))).toBe(false);expect(registry.receive(actor,{...receipt("applied"),clientInstanceId:fixture.foreignClient})).toBe(false);expect(registry.receive(actor,{...receipt("applied"),actionSequence:5})).toBe(false);expect(registry.receive(actor,receipt("applied"))).toBe(false);await Promise.resolve();expect(ready).toBe(false);registry.posted(actor,{...fixture.owner,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]},fixture.owner.clientInstanceId);expect(registry.receive(actor,receipt("applied"))).toBe(true);expect(await wait).toBe(true);expect(registry.receive(actor,receipt("applied"))).toBe(false);pause.release();
});
test("unavailable, capacity exhaustion, and retirement cannot claim ready",async()=>{
 for(const reason of ["unavailable","capacity","retirement"]){const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,child=root.hold(),registry=new ActorPublicationReceiptsV1(1),actor={};registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,child);if(reason==="capacity")registry.begin(actor,{...fixture.owner,actionSequence:5},fixture.owner.clientInstanceId,root.hold());if(reason==="retirement")registry.close();if(reason==="unavailable"){registry.posted(actor,{...fixture.owner,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]},fixture.owner.clientInstanceId);expect(registry.receive(actor,receipt("unavailable"))).toBe(true);}root.finish(true);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();registry.close();}
});

test("opt-in action survives worker roundtrip and nontrue flags are refused",()=>{
 const action={kind:"browser-actor-action",...fixture.owner,payload:{kind:"ui-intent",bytes:[1]},publicationReceipt:true};
 expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(action as any))).toEqual(action);
 expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({...action,publicationReceipt:false} as any))).toThrow("browserActorAction.publicationReceipt: invalid");
 const ordinary={...action} as any;delete ordinary.publicationReceipt;expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(ordinary))).toEqual(ordinary);
});

test("independent AJV schema agrees on receipt fixtures and refusals",()=>{
 const schema=JSON.parse(readFileSync("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🧬️publication-receipt.schema.json","utf8"));const validate=new Ajv2020().compile(schema);
 expect(fixture.owner.appChannelVersion).toBe(BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION);
 expect(validate({...receipt("applied"),appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION})).toBe(true);
 for(const status of fixture.statuses)expect(validate(receipt(status as any))).toBe(true);
 for(const bad of [{...receipt("applied"),appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION-1},{...receipt("applied"),status:"unknown"},{...receipt("applied"),clientInstanceId:"invalid"},{...receipt("applied"),extra:1}])expect(validate(bad)).toBe(false);
});

test("a missing publication receipt expires without blocking later admissions or claiming drain", async () => {
 const timers=new Map<number,()=>void>();let time=0,nextTimer=0;
 const advance=(value:number)=>{time=value;for(const [id,callback] of [...timers]){timers.delete(id);callback();}};
 const registry=new ActorPublicationReceiptsV1(1,{now:()=>time,after:(callback,_duration)=>{const id=++nextTimer;timers.set(id,callback);return()=>{timers.delete(id);};}});
 const actor={},barrier=new ActorMutationBarrierV1(2),reply=(owner:typeof fixture.owner)=>({...owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[]});
 registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,barrier.admit()!);registry.posted(actor,reply(fixture.owner),fixture.owner.clientInstanceId);
 advance(fixture.expiry.before);expect(registry.receive({},receipt("applied"))).toBe(false);expect(timers.size).toBe(1);
 advance(fixture.expiry.deadline);expect(registry.receive(actor,receipt("applied"))).toBe(false);expect(timers.size).toBe(0);
 const next={...fixture.owner,actionSequence:fixture.expiry.nextSequence};registry.begin(actor,next,next.clientInstanceId,barrier.admit()!);registry.posted(actor,reply(next),next.clientInstanceId);
 expect(registry.receive(actor,{...receipt("applied"),actionSequence:next.actionSequence})).toBe(true);expect(timers.size).toBe(0);
 const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();registry.close();
});

test("late scheduler cannot accept at the exact deadline or affect a successor action",async()=>{
 let time=0;const callbacks:Array<()=>void>=[];const barrier=new ActorMutationBarrierV1(4),registry=new ActorPublicationReceiptsV1(2,{now:()=>time,after:callback=>{callbacks.push(callback);return()=>{};}}),actor={};
 const reply={...fixture.owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[]};
 registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,barrier.admit()!);registry.posted(actor,reply,fixture.owner.clientInstanceId);time=fixture.expiry.deadline;
 expect(registry.receive(actor,receipt("applied"))).toBe(false);
 const next={...fixture.owner,actionSequence:fixture.owner.actionSequence+1};registry.begin(actor,next,next.clientInstanceId,barrier.admit()!);registry.posted(actor,{...reply,actionSequence:next.actionSequence},next.clientInstanceId);expect(registry.receive(actor,receipt("applied"))).toBe(false);
 callbacks.slice(0,1).forEach(callback=>callback());expect(registry.receive(actor,{...receipt("applied"),actionSequence:next.actionSequence})).toBe(true);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();registry.close();
});

test("one timer follows the earliest claim and ignores stale callbacks after rearm and close",async()=>{
 let time=0,nextId=0;const active=new Map<number,()=>void>(),all=new Map<number,()=>void>();const barrier=new ActorMutationBarrierV1(4),actor={},registry=new ActorPublicationReceiptsV1(2,{now:()=>time,after:callback=>{const id=++nextId;active.set(id,callback);all.set(id,callback);return()=>{active.delete(id);};}});
 const owner=fixture.owner,next={...owner,actionSequence:owner.actionSequence+1},reply=(value:typeof owner)=>({...value,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[]});
 registry.begin(actor,owner,owner.clientInstanceId,barrier.admit()!);const stale=nextId;time=100;registry.begin(actor,next,next.clientInstanceId,barrier.admit()!);expect(active.size).toBe(1);
 registry.posted(actor,reply(owner),owner.clientInstanceId);expect(registry.receive(actor,receipt("applied"))).toBe(true);expect(active.size).toBe(1);
 time=fixture.expiry.deadline;all.get(stale)!();registry.posted(actor,reply(next),next.clientInstanceId);expect(registry.receive(actor,{...receipt("applied"),actionSequence:next.actionSequence})).toBe(true);expect(active.size).toBe(0);
 const later={...owner,actionSequence:owner.actionSequence+2};registry.begin(actor,later,later.clientInstanceId,barrier.admit()!);const afterClose=nextId;expect(active.size).toBe(1);registry.close();expect(active.size).toBe(0);all.get(afterClose)!();const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();
});

test("deadline vectors agree with an independent SQLite time oracle even when delivery is late",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT CAST(? < ? AND ? < ? AS INTEGER) AS accepted");
 for(const row of fixture.expiryCases){
  const expected=(oracle.get(row.postedAt,fixture.expiry.deadline,row.receiptAt,fixture.expiry.deadline) as {accepted:number}).accepted===1;expect(expected).toBe(row.accepted);
  let time=0;const finished:boolean[]=[];let scheduled=0;const registry=new ActorPublicationReceiptsV1(1,{now:()=>time,after:()=>{scheduled++;return()=>{scheduled--;};}}),actor={};
  registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,{finish:(confirmed:boolean)=>finished.push(confirmed)} as any);
  const reply={...fixture.owner,kind:"browser-actor-action-result" as const,outcome:"guest-applied" as const,mutationCount:0,commit:null,hostEffects:[],historyPatches:[]};
  time=row.postedAt;registry.posted(actor,reply,fixture.owner.clientInstanceId);time=row.receiptAt;expect(registry.receive(actor,receipt("applied"))).toBe(expected);expect(finished).toEqual([expected]);expect(scheduled).toBe(0);registry.close();expect(finished).toHaveLength(1);
 }
});

test("rejected publication clears its timer and a stale callback cannot finish the hold twice",()=>{
 const finished:boolean[]=[];let callback=()=>{},active=false;const registry=new ActorPublicationReceiptsV1(1,{now:()=>0,after:fn=>{callback=fn;active=true;return()=>{active=false;};}}),actor={};
 registry.begin(actor,fixture.owner,fixture.owner.clientInstanceId,{finish:(confirmed:boolean)=>finished.push(confirmed)} as any);expect(active).toBe(true);
 registry.posted(actor,{...fixture.owner,kind:"browser-actor-action-result",outcome:"rejected",reason:"action-busy",mutationCount:0,commit:null,hostEffects:[],historyPatches:[]},fixture.owner.clientInstanceId);
 expect(active).toBe(false);expect(finished).toEqual([false]);callback();registry.close();expect(finished).toEqual([false]);
});
