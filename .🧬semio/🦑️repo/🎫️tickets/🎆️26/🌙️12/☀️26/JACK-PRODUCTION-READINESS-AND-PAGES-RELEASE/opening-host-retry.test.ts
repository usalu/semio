import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./opening-dispose.json";
import {ShardRequestTransport} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts";
import {ShardExactActivations} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";

test("an unpublished retained Original can be retried through its host owner",()=>{
 const posted:unknown[]=[],worker={onmessage:null as any,onerror:null as any,onmessageerror:null as any,postMessage:(v:unknown)=>posted.push(v),terminate(){}};
 const state:any={createWorker:()=>worker,now:()=>0,shards:[],actorActivations:new Map(),actorShard:new Map(),originalClosures:new Map(),originalReturns:new Map(),originalWorkStock:{returnClosed:async()=>{}}};
 const hub:any={state,watchdog:{noteLiveness(){}}},transport=new ShardRequestTransport(hub),slot=transport.spawnShard(0);state.shards.push(slot);
 const actor=fixture.actor,generation=BigInt(fixture.generation),operation=BigInt(fixture.operation),originalGeneration=BigInt(fixture.originalGeneration),owner={slot,actorId:actor,generation,originalAdmission:{operation,generation:originalGeneration},teardownPosted:true,instance:null,close:null,returned:null};state.originalClosures.set(operation,owner);
 worker.onmessage({data:{kind:"original-source-close",actorId:actor,activationGeneration:generation,operation,generation:originalGeneration,sourceClosed:false}});expect(state.originalClosures.get(operation)).toBe(owner);
 new ShardExactActivations(hub).dispose(actor);
 const db=new Database(":memory:");try{const expected=db.query("SELECT 1 AS count").get() as {count:number};expect(posted.length).toBe(expected.count)}finally{db.close()}
});
