/** 💥️ Contract: a worker that fails one job after the other gets a growing pause, counted in rounds; a job that ran ends it.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {FAILING_WORKERS_POLICY_V1,FailingWorkersV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("the paused workers equal the Python model on every vector, with the declared policy",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(vectors.cases.map(row=>row.asks.map(ask=>ask.held)));
 const {inRow,baseSeconds,maximumSeconds,codes}=vectors;
 expect({version:1,inRow,baseSeconds,maximumSeconds,codes}).toEqual({...FAILING_WORKERS_POLICY_V1,codes:[...FAILING_WORKERS_POLICY_V1.codes]});
 for(const row of vectors.cases){
  let clock=0;const failing=new FailingWorkersV1(()=>clock);
  for(const [kind,worker,code,at] of row.steps as [string,string,number|null,number][]){clock=at;if(kind==="succeed")failing.succeed(worker);else failing.fail(worker,code!,row.machines);}
  for(const ask of row.asks){clock=ask.at;expect([...failing.held()],`${row.name} at ${ask.at}`).toEqual(ask.held);}
 }
});

test("the failure that opens a pause says how long it is, a worker that left is forgotten",()=>{
 const failing=new FailingWorkersV1(()=>0);
 expect(Array.from({length:6},()=>failing.fail("m07",14,10))).toEqual([undefined,undefined,undefined,undefined,15,undefined]);
 expect(failing.pause("m07")).toEqual({untilMs:15000,round:1});
 failing.forget("m07");expect([...failing.held()]).toEqual([]);
});
