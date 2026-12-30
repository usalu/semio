import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️vectors.json" with {type:"json"};
import {artifacts,type ArtifactState} from "../../🧾️document-state/🟦️.ts";
import {ActorMutationBarrierV1} from "../../🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import {trackLegacySendV1,transferTrackedLegacySendsV1} from "../🟦️.ts";

test("detached send transfers exact-client completion and confirmation",async()=>{
 const schema={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:1,items:{type:"object",required:["name","confirmed","client","current","ready"],additionalProperties:false,properties:{name:{type:"string"},confirmed:{type:"boolean"},client:{type:"string"},current:{type:"string"},ready:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 for(const row of fixture.cases){
  const oracle=db.query("select (?1=?2 and ?3=1) as ready").get(row.client,row.current,Number(row.confirmed)) as {ready:number};expect(Boolean(oracle.ready)).toBe(row.ready);
  const state={runtimeKey:"tracker-test",openClientInstanceId:row.client,browserActorReservation:null,closed:false,docAbort:new AbortController()} as unknown as ArtifactState;
  artifacts.set(state.runtimeKey,state);const entered=Promise.withResolvers<void>(),end=Promise.withResolvers<void>(),barrier=new ActorMutationBarrierV1(8);
  const actor={invalidateMutationPreparation:()=>barrier.invalidate(),trackLegacySend:async(work:()=>Promise<void>,current:()=>boolean)=>{const hold=barrier.admit();if(!hold)barrier.invalidate();let success=false;try{await work();success=true}finally{hold?.finish(success&&current())}}};
  try{
   const work=trackLegacySendV1(state,row.client,async()=>{entered.resolve();await end.promise},undefined,()=>row.confirmed);
   await entered.promise;state.browserActorReservation=actor as never;state.openClientInstanceId=row.current;transferTrackedLegacySendsV1(state,actor as never);
   const pause=barrier.pause()!,waiting=pause.wait(new AbortController().signal);let settled=false;void waiting.then(()=>{settled=true});await Promise.resolve();expect(settled).toBe(false);end.resolve();await work;expect(await waiting).toBe(row.ready);pause.release();
  }finally{end.resolve();artifacts.delete(state.runtimeKey)}
 }
});

test("an unconfirmed detached send invalidates a later owner",async()=>{
 const state={runtimeKey:"tracker-test",openClientInstanceId:"a",browserActorReservation:null,closed:false,docAbort:new AbortController()} as unknown as ArtifactState;artifacts.set(state.runtimeKey,state);
 const barrier=new ActorMutationBarrierV1(8),actor={invalidateMutationPreparation:()=>barrier.invalidate(),trackLegacySend:async()=>{}};
 try{await trackLegacySendV1(state,"a",async()=>{},undefined,()=>false);state.browserActorReservation=actor as never;transferTrackedLegacySendsV1(state,actor as never);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release()}finally{artifacts.delete(state.runtimeKey)}
});

test("bounded overflow preserves the effect and poisons future readiness",async()=>{
 const state={runtimeKey:"tracker-limit",openClientInstanceId:"a",browserActorReservation:null,closed:false,docAbort:new AbortController()} as unknown as ArtifactState;artifacts.set(state.runtimeKey,state);
 const barrier=new ActorMutationBarrierV1(8),actor={invalidateMutationPreparation:()=>barrier.invalidate(),trackLegacySend:async(work:()=>Promise<void>,current:()=>boolean)=>{const hold=barrier.admit();let ok=false;try{await work();ok=true}finally{hold?.finish(ok&&current())}}},end=Promise.withResolvers<void>();let performed=false;
 try{const first=trackLegacySendV1(state,"a",async()=>{await end.promise},1);await trackLegacySendV1(state,"a",async()=>{performed=true},1);expect(performed).toBe(true);state.browserActorReservation=actor as never;transferTrackedLegacySendsV1(state,actor as never);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);end.resolve();await first;pause.release()}finally{end.resolve();artifacts.delete(state.runtimeKey)}
});
test("repeated transfer attaches a pending effect only once to the same actor",async()=>{
 const state={runtimeKey:"tracker-duplicate",openClientInstanceId:"a",browserActorReservation:null,closed:false,docAbort:new AbortController()} as unknown as ArtifactState;artifacts.set(state.runtimeKey,state);
 const end=Promise.withResolvers<void>();let attaches=0;const actor={invalidateMutationPreparation:()=>{},trackLegacySend:async(work:()=>Promise<void>,current:()=>boolean)=>{attaches++;await work();expect(current()).toBe(true)}};
 try{const work=trackLegacySendV1(state,"a",async()=>{await end.promise});state.browserActorReservation=actor as never;transferTrackedLegacySendsV1(state,actor as never);transferTrackedLegacySendsV1(state,actor as never);expect(attaches).toBe(1);end.resolve();await work;await Promise.resolve()}finally{end.resolve();artifacts.delete(state.runtimeKey)}
});
