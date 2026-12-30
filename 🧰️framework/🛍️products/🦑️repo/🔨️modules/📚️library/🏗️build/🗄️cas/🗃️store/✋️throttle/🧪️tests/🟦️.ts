import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasTouchThrottleV1} from "../🟦️.ts";
import {createCasStoreV1} from "../../🟦️.ts";
import {createCasGuardV1} from "../../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

type ReadV1=readonly [string,number];
const play=(windowMs:number,maximum:number,reads:readonly ReadV1[]):boolean[]=>{const throttle=createCasTouchThrottleV1(windowMs,maximum);return reads.map(([key,at])=>throttle.admit(key,at));};

test("the throttle admits the reads the vectors name",()=>{
 for(const row of vectors.cases)expect([row.id,play(row.windowMs,row.maximum,row.reads.map(read=>[read[0] as string,read[1] as number]))]).toEqual([row.id,row.reads.map(read=>read[2] as boolean)]);
});

test("an independent Python model admits the same of 4,000 seeded reads",()=>{
 let seed=20261229;const next=():number=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const cases=Array.from({length:8},(_,index)=>{let at=0;return {windowMs:[0,50,400,1000][index%4]!,maximum:[3,20][index%2]!,reads:Array.from({length:500},():ReadV1=>[String(Math.floor(next()*30)),at+=Math.floor(next()*20)])};});
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.stderr).toBe("");expect(cases.map(row=>play(row.windowMs,row.maximum,row.reads))).toEqual(JSON.parse(run.stdout));
});

test("the memory of the throttle is bounded by two generations",()=>{
 const throttle=createCasTouchThrottleV1(60000,100);
 for(let index=0;index<10000;index++)throttle.admit(String(index),index);
 expect(throttle.size()).toBeLessThanOrEqual(200);
});

test("6,000 objects read three times within the window leave one row each in the ledger, before the read answers",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"touch-once-")),now=():number=>2_000_000_000,store=createCasStoreV1({root,now,guard:createCasGuardV1({root,policy:CAS_POLICY_V1,now,partition:()=>undefined,usage:async()=>0})});
 const hashes=Array.from({length:6000},(_,index)=>index.toString(16).padStart(64,"0").split("").reverse().join("")),rows=():number=>readdirSync(join(root,"v1","l")).flatMap(shard=>readdirSync(join(root,"v1","l",shard)).map(name=>readFileSync(join(root,"v1","l",shard,name),"utf8").split("\n").length-1)).reduce((sum,count)=>sum+count,0);
 try{
  await store.touch(hashes[0]!);expect(rows()).toBe(1);
  for(let round=0;round<3;round++)for(const hash of hashes)await store.touch(hash);
  expect(rows()).toBe(6000);
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);
