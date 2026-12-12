/** 🌊️ Contract: a follow turn drains a backlog in rounds (ingest, apply, repeat) while it makes progress, instead of one bounded round per publish turn; local work that waits ends the drain after the round in flight.
 * @see ../🟦️.ts */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {APPLY_TAKE_V1,closeReplicaV1,followDrainDueV1,followOnceV1,holdInboundForPublishV1,joinV1,openReplicaV1,seedV1,type ReplicaOptionsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

setDefaultTimeout(180_000);
const scratch:string[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`drain-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const fast={pollMilliseconds:10,scanSeconds:3600,walkSeconds:3600,sweepMilliseconds:3_600_000,watch:false,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,applyMilliseconds:60_000};
const options=(name:string,store:string):ReplicaOptionsV1=>{const code=temp(`${name}-code`);put(code,"x/🟦️.ts","export const a=1;\n");return {worktree:temp(name),storeRoot:store,originId:`g1-${name}`,groupId:"g1",codeRoot:code,git:{present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)},...fast} as ReplicaOptionsV1;};

type Fixture=Readonly<{budgetMilliseconds:number;cases:readonly Readonly<{name:string;input:Parameters<typeof followDrainDueV1>[0];due:boolean}>[]}>;
const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🌊️drain.json"),"utf8")) as Fixture;

test("the drain rule matches the shared fixture and the schema budget",()=>{
 expect(fixture.budgetMilliseconds).toBe(schema.definitions.Drain.const.budgetMilliseconds);
 for(const row of fixture.cases)expect(followDrainDueV1(row.input),row.name).toBe(row.due);
});

const FILES=APPLY_TAKE_V1+500;

const backlog=async(name:string,files:number=FILES):Promise<{seeded:ReplicaOptionsV1;receiver:ReplicaOptionsV1}>=>{
 const store=temp(`${name}-store`),source=options(`${name}-src`,store);
 for(let index=0;index<files;index++)put(source.worktree,`bulk/${String(index).padStart(5,"0")}.txt`,`file ${index}\n`);
 await seedV1(source);
 return {seeded:source,receiver:options(`${name}-dst`,store)};
};

test("one follow turn applies a backlog larger than one apply round",async()=>{
 const {receiver}=await backlog("drain");
 const replica=await openReplicaV1(receiver);
 try{
  const result=await followOnceV1(replica);
  expect(result.applied).toBeGreaterThan(APPLY_TAKE_V1);
  expect(result.queued).toBe(0);
 }finally{await closeReplicaV1(replica);}
});

test("local work that waits ends the drain after one round",async()=>{
 const {receiver}=await backlog("held");
 const replica=await openReplicaV1(receiver);
 try{
  holdInboundForPublishV1(replica,()=>true,500);
  const result=await followOnceV1(replica);
  expect(result.applied).toBeGreaterThan(0);
  expect(result.applied).toBeLessThanOrEqual(APPLY_TAKE_V1);
  expect(result.queued).toBeGreaterThan(0);
 }finally{await closeReplicaV1(replica);}
});

test("a round that the apply budget cut is saturated: the turn goes on until the backlog is gone",async()=>{
 const {receiver}=await backlog("cut",400);
 const replica=await openReplicaV1({...receiver,applyMilliseconds:1});
 try{
  const result=await followOnceV1(replica);
  expect(result.applied).toBe(400);
  expect(result.queued).toBe(0);
 }finally{await closeReplicaV1(replica);}
});
