import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../../📨️messages/🧬️unadopted/🔣️.json" with {type:"json"};
import fixture from "../../📨️messages/🧬️unadopted/📋️vectors.json" with {type:"json"};
import {ShardRequestTransport} from "../../📬️request-transport/🟦️.ts";

test("only the exact unadopted proof returns the failed admission",async()=>{
 expect(new Ajv().validate(schema,fixture.valid)).toBe(true);
 const worker={onmessage:null as any,onerror:null as any,onmessageerror:null as any,postMessage(){},terminate(){}};let returns=0;
 const state:any={createWorker:()=>worker,now:()=>0,shards:[],actorActivations:new Map(),actorShard:new Map([["alpha",0]]),originalClosures:new Map(),originalReturns:new Map(),coreModules:{release(){}},originalWorkStock:{returnClosed:async()=>{returns++;}}};
 const hub:any={state,watchdog:{noteLiveness(){}},routing:{recycleIdle(){}}};const transport=new ShardRequestTransport(hub),slot=transport.spawnShard(0);state.shards.push(slot);slot.actorIds.add("alpha");
 const owner={slot,actorId:"alpha",generation:1n,originalAdmission:{operation:7n,generation:2n},unadoptedRequestId:"r1",available:true,activated:false};state.actorActivations.set("alpha",owner);state.originalClosures.set(7n,owner);
 const msg={...fixture.valid,activationGeneration:1n,operation:7n,generation:2n};
 for(const field of Object.keys(fixture.foreign)){const bad=(fixture.foreign as any)[field];worker.onmessage({data:{...msg,[field]:["activationGeneration","operation","generation"].includes(field)?BigInt(bad):bad}});}
 expect(returns).toBe(0);expect(state.actorActivations.has("alpha")).toBe(true);
 worker.onmessage({data:msg});worker.onmessage({data:msg});for(let i=0;i<8;i++)await Promise.resolve();
 expect(returns).toBe(1);expect(state.actorActivations.has("alpha")).toBe(false);expect(state.originalClosures.has(7n)).toBe(false);
});
