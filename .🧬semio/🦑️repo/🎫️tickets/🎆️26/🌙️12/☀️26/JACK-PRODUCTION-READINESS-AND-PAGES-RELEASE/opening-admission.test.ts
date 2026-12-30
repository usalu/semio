import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {ShardExactActivations} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";
import fixture from "./opening-admission-cases.json";
import {KernelOriginalBootstrapStock,RootOriginalBootstrapOwner,originalBootstrapStockFromWire} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import stockFixture from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🧪️tests/🧫️fixtures/🔣️.json";

function subject(failures=0){
 const waiting:Array<{resolve:(value:any)=>void;reject:(reason:unknown)=>void}>=[],posts:any[]=[],returns:any[]=[],succeeded:any[]=[];
 const slot={index:0,available:true,actorIds:new Set<string>(),worker:{postMessage:(message:any)=>posts.push(message)}};
 const state={actorActivations:new Map(),actorShard:new Map<string,number>(),originalClosures:new Map(),shards:[slot],activationGeneration:0n,originalWorkStock:{admit:()=>new Promise((resolve,reject)=>waiting.push({resolve,reject})),returnClosed:async(value:any,closed:boolean)=>{expect(closed).toBe(true);returns.push(value);if(failures-->0)throw Error("return-denied");succeeded.push(value)}},actorsPastFirstTurn:new Set(),coreModules:{seeds:()=>[],release:()=>{}}};
 const hub={state,routing:{assignShard:(id:string)=>{state.actorShard.set(id,0);slot.actorIds.add(id);return slot}},transport:{nextRequestId:()=>"request",send:async(_:unknown,row:any,_id:unknown,posted:()=>void)=>{posted();posts.push(row)}}};
 return {waiting,posts,returns,succeeded,state,owner:new ShardExactActivations(hub as never)};
}
const start=(owner:ShardExactActivations)=>owner.activate("alpha","https://fixture.invalid/module.js",[],{} as never);
const tick=async()=>{for(let i=0;i<8;i++)await Promise.resolve()};

test("cancel during admission forbids publication and returns the exact Original",async()=>{
 const x=subject(),original={operation:1n},attempt=start(x.owner);const observed=attempt.then(()=>"resolved",()=>"rejected");x.owner.dispose("alpha");x.waiting[0]!.resolve(original);expect(await observed).toBe("rejected");
 expect(x.posts).toHaveLength(fixture.cancel.posts);expect(x.returns).toEqual([original]);expect(x.succeeded).toEqual([original]);expect(x.state.actorShard.has("alpha")).toBe(false);expect(x.state.actorActivations.has("alpha")).toBe(false);
});

test("a denied Original return stays owned and retries exactly once before same-id replacement",async()=>{
 const x=subject(1),original={operation:1n},attempt=start(x.owner);const observed=attempt.then(()=>"resolved",()=>"rejected");x.owner.dispose("alpha");x.waiting[0]!.resolve(original);expect(await observed).toBe("rejected");
 await expect(start(x.owner)).rejects.toThrow();expect(x.posts).toHaveLength(fixture.retry.posts);expect(x.returns).toEqual([original]);expect(x.succeeded).toEqual([]);
 x.owner.dispose("alpha");x.owner.dispose("alpha");await tick();expect(x.returns).toEqual([original,original]);expect(x.succeeded).toEqual([original]);
 const retry=start(x.owner);x.waiting[1]!.resolve({operation:2n});await retry;expect(x.posts).toHaveLength(fixture.replacement.posts);expect(x.posts[0].activationGeneration.toString()).toBe(fixture.replacement.generation);
 const db=new Database(":memory:");try{const oracle=db.query("select count(*) total,count(distinct op) distinct_ops from json_each(?) cross join (select 1 op)").get(JSON.stringify(x.succeeded.map(()=>1))) as {total:number;distinct_ops:number};expect(oracle.total).toBe(fixture.retry.successes);expect(oracle.distinct_ops).toBe(1)}finally{db.close()}
});

test("failed pre-post setup retains its Original for a later dispose retry",async()=>{
 const x=subject(1),original={operation:3n};(x.owner as any).hub.transport.nextRequestId=()=>{throw Error("setup-denied")};
 const attempt=start(x.owner);x.waiting[0]!.resolve(original);await expect(attempt).rejects.toThrow("unposted-admission-held");expect(x.returns).toEqual([original]);
 x.owner.dispose("alpha");await tick();expect(x.returns).toEqual([original,original]);expect(x.succeeded).toEqual([original]);
});

test("delayed actual funded Original stays held on refusal and retires on retry",async()=>{
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockFixture)),root=new RootOriginalBootstrapOwner(stock),x=subject();let release!:()=>void,entered!:()=>void,attempts=0;
 const gate=new Promise<void>(done=>release=done),ready=new Promise<void>(done=>entered=done);(x.state as any).originalWorkStock={admit:async()=>{const admission=await root.admit();entered();await gate;return admission},returnClosed:async(admission:any,closed:boolean)=>{if(++attempts===1)throw Error("injected-return-denial");await root.returnClosed(admission,closed)}};
 const attempt=start(x.owner),observed=attempt.then(()=>"resolved",()=>"rejected");await ready;expect(stock.liveSources).toBe(1);const remaining=stock.fuelRemaining;x.owner.dispose("alpha");release();expect(await observed).toBe("rejected");expect(stock.liveSources).toBe(1);expect(x.posts).toHaveLength(0);await expect(start(x.owner)).rejects.toThrow();
 x.owner.dispose("alpha");await tick();expect(stock.liveSources).toBe(0);expect(stock.fuelRemaining).toBe(remaining);expect(attempts).toBe(2);
});
