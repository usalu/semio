import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {ShardExactActivations} from "../../🪪️exact-activation/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

function subject(){
 const waiting:Array<{resolve:(value:unknown)=>void;reject:(reason:unknown)=>void}>=[],sent:Array<{actorId:string;generation:bigint}>=[],closed:unknown[]=[];
 const slot={index:0,actorIds:new Set<string>()};
 const state={actorActivations:new Map(),actorShard:new Map<string,number>(),originalClosures:new Map(),shards:[slot],activationGeneration:0n,originalWorkStock:{admit:()=>new Promise((resolve,reject)=>waiting.push({resolve,reject})),returnClosed:async(value:unknown)=>{closed.push(value);}},actorsPastFirstTurn:new Set(),coreModules:{seeds:()=>[]}};
 const hub={state,routing:{assignShard:(id:string)=>{state.actorShard.set(id,0);slot.actorIds.add(id);return slot;}},transport:{nextRequestId:()=>"request",send:async(_:unknown,row:{actorId:string;activationGeneration:bigint})=>{sent.push({actorId:row.actorId,generation:row.activationGeneration});}}};
 return {waiting,sent,closed,state,hub,owner:new ShardExactActivations(hub as never)};
}
const start=(owner:ShardExactActivations,id:string)=>owner.activate(id,"https://fixture.invalid/module.js",[],{} as never);

test("concurrent admissions allocate unique generations in actual send order",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){
  const {waiting,sent,owner}=subject(),runs=row.actors.map(actor=>start(owner,actor));
  for(const index of row.release){waiting[index]!.resolve({});await Promise.resolve();await Promise.resolve();}
  await Promise.all(runs);
  const oracle=db.query("select json_group_array(json_extract(?1,'$['||value||']')) as actors from json_each(?2)").get(JSON.stringify(row.actors),JSON.stringify(row.release)) as {actors:string};
  expect(sent.map(value=>value.actorId)).toEqual(row.sent);expect(sent.map(value=>value.actorId)).toEqual(JSON.parse(oracle.actors));expect(sent.map(value=>value.generation)).toEqual([1n,2n]);
 }}finally{db.close();}
});

test("only one admission may be pending for an actor, and a refused admission can retry",async()=>{
 const {waiting,owner}=subject(),first=start(owner,"alpha");
 await expect(start(owner,"alpha")).rejects.toThrow("actor-close.activation-already-owned");
 expect(waiting).toHaveLength(1);waiting[0]!.reject(Error("refused"));await expect(first).rejects.toThrow("refused");
 const retry=start(owner,"alpha");expect(waiting).toHaveLength(2);waiting[1]!.resolve({});await retry;
});


test("an admitted operation is returned if request setup fails before posting",async()=>{
 const {waiting,closed,hub,owner}=subject(),operation={id:"synthetic"};
 hub.transport.nextRequestId=()=>{throw Error("setup failed");};
 const attempt=start(owner,"alpha");waiting[0]!.resolve(operation);
 await expect(attempt).rejects.toThrow("setup failed");expect(closed).toEqual([operation]);
});

test("an admission overtaken by generation exhaustion is returned",async()=>{
 const {waiting,closed,state,owner}=subject(),operation={id:"synthetic"};
 const attempt=start(owner,"alpha");state.activationGeneration=0xffffffffffffffffn;waiting[0]!.resolve(operation);
 await expect(attempt).rejects.toThrow("actor-close.activation-generation-exhausted");expect(closed).toEqual([operation]);
});


test("an unposted transport failure returns admission and permits retry",async()=>{
 const {waiting,closed,state,hub,owner}=subject(),operation={id:"synthetic"};
 hub.transport.send=async()=>{throw Error("post failed");};
 const attempt=start(owner,"alpha");waiting[0]!.resolve(operation);await expect(attempt).rejects.toThrow("post failed");
 expect(closed).toEqual([operation]);expect(state.actorActivations.has("alpha")).toBe(false);expect(state.actorShard.has("alpha")).toBe(false);
 hub.transport.send=async()=>{};const retry=start(owner,"alpha");waiting[1]!.resolve({});await retry;
});

test("a posted worker rejection retains original custody until source close",async()=>{
 const {waiting,closed,state,hub,owner}=subject(),operation={id:"synthetic"};
 hub.transport.send=async(_slot:unknown,_row:unknown,_id:unknown,posted?:()=>void)=>{posted?.();throw Error("worker rejected");};
 const attempt=start(owner,"alpha");waiting[0]!.resolve(operation);await expect(attempt).rejects.toThrow("worker rejected");
 expect(closed).toEqual([]);expect(state.actorActivations.has("alpha")).toBe(true);
});


test("an unposted failure preserves a preassigned actor route",async()=>{
 const {waiting,state,hub,owner}=subject();state.actorShard.set("alpha",0);state.shards[0]!.actorIds.add("alpha");
 hub.transport.send=async()=>{throw Error("post failed");};
 const attempt=start(owner,"alpha");waiting[0]!.resolve({});await expect(attempt).rejects.toThrow("post failed");
 expect(state.actorShard.get("alpha")).toBe(0);expect(state.shards[0]!.actorIds.has("alpha")).toBe(true);
});
