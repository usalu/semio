import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./opening-retirement-cases.json";
import {ShardRequestTransport} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts";
import {ShardExactActivations} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";
const flush=async()=>{for(let i=0;i<20;i++)await Promise.resolve()};
function make(published=false){
 const sent:any[]=[],worker:any={onmessage:null,onerror:null,onmessageerror:null,postMessage:(v:any)=>sent.push(v),terminate(){}};let returns=0,accepted=0,fail=true,release!:()=>void;const gate=new Promise<void>(r=>release=r);
 const state:any={createWorker:()=>worker,now:()=>0,shards:[],actorActivations:new Map(),actorShard:new Map(),originalClosures:new Map(),originalReturns:new Map(),pending:new Map(),outstandingEffectsByActor:new Map(),coreModules:{release(){}},originalWorkStock:{async returnClosed(){returns++;if(fail){fail=false;throw Error("paid return denied")}await gate;accepted++}}};
 const hub:any={state,watchdog:{noteLiveness(){}},routing:{recycleIdle(){}},effects:{abortOutstandingEffects(){}}},transport=new ShardRequestTransport(hub),slot=transport.spawnShard(0);state.shards.push(slot);hub.transport=transport;const host=new ShardExactActivations(hub);hub.activations=host;
 const owner:any={slot,actorId:"a",generation:7n,originalAdmission:{operation:19n,generation:4n},unadoptedRequestId:"r1",teardownPosted:false,instance:null,close:null,returned:null,available:true,activated:published,dead:false,operationsAllowed:true};state.actorActivations.set("a",owner);state.actorShard.set("a",0);slot.actorIds.add("a");
 const reply=(fields:any)=>worker.onmessage({data:{kind:"original-source-close",actorId:"a",activationGeneration:7n,operation:19n,generation:4n,...fields}});
 return {sent,worker,state,slot,owner,host,reply,release,counts:()=>({returns,accepted})};
}
test("unpublished closes fence attempts and preserve proof across paid refusal",async()=>{
 const x=make();x.host.dispose("a");expect(x.sent).toHaveLength(1);expect(x.sent[0].closeAttempt).toBe(cases.first);x.host.dispose("a");expect(x.sent).toHaveLength(1);
 for(const row of [{closeAttempt:0,sourceClosed:false},{closeAttempt:2,sourceClosed:false},{sourceClosed:false},{closeAttempt:1,sourceClosed:false,activationGeneration:8n},{closeAttempt:1,sourceClosed:false,operation:20n}])x.reply(row);x.host.dispose("a");expect(x.sent).toHaveLength(1);
 x.reply({closeAttempt:1,sourceClosed:false});x.host.dispose("a");expect(x.sent).toHaveLength(2);expect(x.sent[1].closeAttempt).toBe(cases.second);x.reply({closeAttempt:1,sourceClosed:false});x.host.dispose("a");expect(x.sent).toHaveLength(2);
 x.reply({closeAttempt:2,sourceClosed:true});await flush();expect(x.counts()).toEqual({returns:1,accepted:0});expect(x.state.originalClosures.get(19n)).toBe(x.owner);
 x.slot.available=false;x.slot.worker={postMessage(){throw Error("removed worker")}};x.host.dispose("a");x.host.dispose("a");await flush();expect(x.counts()).toEqual({returns:2,accepted:0});expect(x.sent).toHaveLength(2);x.release();await flush();expect(x.counts()).toEqual({returns:2,accepted:1});expect(x.state.originalClosures.has(19n)).toBe(false);x.host.dispose("a");expect(x.counts().returns).toBe(2);
 const db=new Database(":memory:");try{expect(db.query("select ? as count").get(cases.accepted)).toEqual({count:x.counts().accepted})}finally{db.close()}
});
test("replaced worker cannot receive an unproved retry; published disposal stays unchanged",()=>{
 const x=make();x.host.dispose("a");x.reply({closeAttempt:1,sourceClosed:false});x.slot.worker={postMessage(){throw Error("foreign worker")}};expect(()=>x.host.dispose("a")).toThrow();expect(x.sent).toHaveLength(1);expect(x.state.originalClosures.get(19n)).toBe(x.owner);
 const y=make(true);y.host.dispose("a");expect(y.sent).toHaveLength(1);expect("closeAttempt" in y.sent[0]).toBe(false);
});

test("an exact unadopted proof survives a denied paid return",async()=>{
 const x=make();x.host.dispose("a");const unadopted=(requestId:string)=>x.worker.onmessage({data:{kind:"original-activation-unadopted",actorId:"a",activationGeneration:7n,operation:19n,generation:4n,requestId}});
 unadopted("foreign");await flush();expect(x.counts().returns).toBe(0);unadopted("r1");await flush();expect(x.counts()).toEqual({returns:1,accepted:0});expect(x.state.originalClosures.get(19n)).toBe(x.owner);
 x.slot.available=false;x.slot.worker={postMessage(){throw Error("removed worker")}};x.host.dispose("a");await flush();expect(x.counts().returns).toBe(2);x.release();await flush();expect(x.counts().accepted).toBe(1);expect(x.state.originalClosures.has(19n)).toBe(false);expect(x.sent).toHaveLength(1);
});
