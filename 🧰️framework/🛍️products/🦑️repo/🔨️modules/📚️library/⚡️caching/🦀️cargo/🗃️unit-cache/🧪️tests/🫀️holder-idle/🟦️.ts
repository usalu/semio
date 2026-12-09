/** 🫀️ Contract: a live holder keeps its lane only while the lane saw work within the declared `pool.holder.idleMilliseconds` or a descendant of the holder (its cargo or rustc child) still runs; a holder that is alive with neither pins nothing, so the collector may evict the lane's bytes. The rule and the process-tree count are tables of vectors that an independent Python implementation reproduces, and the native twin reads the same corpus.
 * @see ../../🧵️lane/🟦️.ts */
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {enterLaneV1,laneHolderLeasedV1,laneLiveV1} from "../../🧵️lane/🟦️.ts";
import {activeDescendantsV1,parseProcessTableV1} from "../../🧯️stall/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const ajv=new Ajv({strict:true});ajv.addSchema(schema);
const validator=(name:string)=>ajv.getSchema(`${schema.$id}#/definitions/${name}`)!;
const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});

test("the lease vectors validate against the schema and the TypeScript rule and an independent Python implementation agree on every one",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({leases:fixture.leaseVectors,tables:fixture.tableVectors}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const python=JSON.parse(run.stdout) as {leases:boolean[];tables:number[]};
 fixture.leaseVectors.forEach((row,index)=>{
  expect(validator("HolderLeaseVector")(row),row.name).toBe(true);
  expect(laneHolderLeasedV1(row,row.idleMilliseconds),row.name).toBe(row.leased);expect(python.leases[index],"python "+row.name).toBe(row.leased);
 });
 fixture.tableVectors.forEach((row,index)=>{
  expect(validator("HolderTableVector")(row),row.name).toBe(true);
  expect(activeDescendantsV1(parseProcessTableV1(row.table,"linux"),row.root),row.name).toBe(row.activeDescendants);expect(python.tables[index],"python "+row.name).toBe(row.activeDescendants);
 });
 expect(UNIT_CACHE_POLICY_V1.pool.holder.idleMilliseconds).toBeGreaterThan(0);
});

test("an alive holder whose lane saw no work for the idle limit pins the lane only while a descendant runs; a fresh lane stays leased and an unreadable process table counts as running work",()=>{
 const root=mkdtempSync(join(base,"hi-")),entered=enterLaneV1(root,"p1a2b3",undefined,["raster"],undefined,"/ws");
 try{
  const now=Date.now(),later=now+2*UNIT_CACHE_POLICY_V1.pool.holder.idleMilliseconds,own={pid:process.pid,ppid:1,state:"S",cpuSeconds:0};
  expect(laneLiveV1(entered.paths,now,()=>[own])).toBe(true);
  expect(laneLiveV1(entered.paths,later,()=>[own])).toBe(false);
  expect(laneLiveV1(entered.paths,later,()=>[own,{pid:process.pid+1,ppid:process.pid,state:"R",cpuSeconds:5}])).toBe(true);
  expect(laneLiveV1(entered.paths,later,()=>[own,{pid:process.pid+1,ppid:process.pid,state:"Z",cpuSeconds:5}])).toBe(false);
  expect(laneLiveV1(entered.paths,later,()=>[])).toBe(true);
 }finally{entered.release();rmSync(root,{recursive:true,force:true});}
});
