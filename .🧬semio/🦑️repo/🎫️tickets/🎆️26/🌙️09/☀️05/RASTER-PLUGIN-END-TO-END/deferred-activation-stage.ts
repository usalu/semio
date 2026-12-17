import {plugin} from "bun";
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const target=resolve("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts");
let source=await readFile(target,"utf8");
assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"4e5a408bb301bff013a8ce7f917889c03934052e731905ca4d549e8433d3c859");
const needle='const result = postponed ? withMoreWork(merged, left) : deferred.length > 0 ? { ...(merged as Record<string, unknown>), deferredEvents: 0 } : merged;';
assert.equal(source.split(needle).length,2);
if(process.argv.includes("--candidate"))source=source.replace(needle,'const result = postponed ? withMoreWork(merged, left) : merged !== null && typeof merged === "object" ? { ...(merged as Record<string, unknown>), deferredEvents: 0 } : merged;');
await plugin({name:"deferred-activation-probe",setup(b){b.onLoad({filter:/exact-activation\/🟦️[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
const {ShardExactActivations}=await import(target);
const fixture=await Bun.file(new URL("./deferred-activation.fixture.json",import.meta.url)).json();
for(const status of fixture.statuses) {
 const actorId="fixture-"+status,worker={},slot={available:true,index:0,worker},activation={available:true,activated:true,operationsAllowed:true,close:null,returned:null,instance:null,actorId,slot,generation:1n,operationGeneration:0n};
 const state={actorActivations:new Map([[actorId,activation]]),actorShard:new Map([[actorId,0]]),shards:[slot]};
 let n=0;const responses=[{uiPatches:[{surface:"s"}],effects:[],status},{uiPatches:[{surface:"s"}],effects:[],status},{uiPatches:[],effects:[],status},{uiPatches:[],effects:[],status}];
 const hub={state,shell:{},transport:{nextRequestId:()=>String(++n),send:async()=>responses.shift()},uiAcknowledgements:{}};
 const lease=new ShardExactActivations(hub as any).captureActorActivation(actorId);
 const budget={} as any,first:any=await lease.turn([{kind:"message",payload:1},{kind:"message",payload:2},{kind:"message",payload:3}] as any,budget);
 assert.equal(first.deferredEvents,fixture.deferredCounts[0]);const stillPending:any=await lease.turn([],budget);assert.equal(stillPending.deferredEvents,fixture.deferredCounts[1]);const other:any=await lease.turn([],budget);assert.equal(other.deferredEvents,fixture.deferredCounts[2]);const resumed:any=await lease.turn([],budget);assert.equal(resumed.deferredEvents,fixture.deferredCounts[3],"a later "+status+" crossing must report the current shared queue after another caller drains it");
}
console.log("actual captured activation reports positive pending and current shared queue zero for idle and more-work");
