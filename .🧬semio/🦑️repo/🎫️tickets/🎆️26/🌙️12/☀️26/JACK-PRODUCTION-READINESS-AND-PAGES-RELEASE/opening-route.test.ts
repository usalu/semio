import assert from "node:assert/strict";
import {test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {ShardExactActivations} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";
import {ShardRouting} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧭️routing/🟦️.ts";
import fixture from "./opening-route-cases.json" with {type:"json"};

const slot=(index:number)=>({index,available:true,actorIds:new Set<string>(),pendingRequestIds:new Set<string>()});

for (const row of fixture) test("an opening refuses a "+row.case+" route before posting",async()=>{
 const validates=new Ajv().compile({type:"object",additionalProperties:false,required:["case","route","returnCount"],properties:{
  case:{enum:["exclusive","released","replaced","unavailable"]},route:{type:["integer","null"],minimum:0},returnCount:{const:1},
 }});
 assert(validates(row),JSON.stringify(validates.errors));
 const original={operation:31n},paid:unknown[]=[],messages:unknown[]=[];
 let issue!:(admission:typeof original)=>void;
 const shards=[slot(0),slot(1)],state={
  shards,actorShard:new Map<string,number>(),actorActivations:new Map(),originalClosures:new Map(),
  activationGeneration:0n,nextRoundRobin:0,exclusiveIndices:new Set([1]),actorsPastFirstTurn:new Set(),
  originalWorkStock:{admit:()=>new Promise<typeof original>(resolve=>issue=resolve),returnClosed:async(admission:unknown,closed:boolean)=>{
   assert(closed);paid.push(admission);
  }},
  coreModules:{seeds:()=>[]},
 };
 const hub={
  state,routing:undefined as unknown as ShardRouting,effects:{abortOutstandingEffects:()=>{}},
  transport:{spawnShard:slot,nextRequestId:()=>"request",send:async(target:ReturnType<typeof slot>,message:unknown,id:string,posted:()=>void)=>{
   assert(target.available,id);posted();messages.push(message);
  }},
 };
 hub.routing=new ShardRouting(hub as never);
 if(row.case==="released") hub.routing.leaseExclusive("alpha");
 const activations=new ShardExactActivations(hub as never);
 const activation=activations.activate("alpha","https://fixture.invalid/module.js",[],{} as never);
 const outcome=activation.then(()=>"posted",()=>"refused");
 if(row.case==="exclusive")hub.routing.leaseExclusive("alpha");
 if(row.case==="released")hub.routing.releaseExclusive("alpha");
 if(row.case==="replaced"){hub.routing.rebuild(0);hub.routing.assignShard("alpha")}
 if(row.case==="unavailable")shards[0]!.available=false;
 issue(original);
 assert.equal(await outcome,"refused");
 assert.deepEqual(messages,[]);
 assert.equal(state.actorActivations.size,0);
 assert.equal(state.actorShard.get("alpha")??null,row.route);
 assert.equal(paid[0],original);
 const oracle=new Database(":memory:");
 try{assert.deepEqual(oracle.query("SELECT COUNT(*) AS returns FROM json_each(?)").get(JSON.stringify(paid.map(value=>value===original))),{returns:row.returnCount})}
 finally{oracle.close()}
});
