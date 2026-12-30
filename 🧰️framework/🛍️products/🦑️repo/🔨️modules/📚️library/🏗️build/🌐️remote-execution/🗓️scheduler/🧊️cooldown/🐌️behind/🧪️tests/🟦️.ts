/** 🐌️ Contract: a worker that is behind a requester is not asked by every new job of it, only again after another code generation or its pause.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {BEHIND_WORKERS_POLICY_V1,BehindWorkersV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("the held workers equal the Python model on every vector, with the declared policy",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(vectors.cases.map(row=>row.asks.map(ask=>ask.held)));
 const {baseSeconds,maximumSeconds,causes}=vectors;
 expect({baseSeconds,maximumSeconds,causes}).toEqual({baseSeconds:BEHIND_WORKERS_POLICY_V1.baseSeconds,maximumSeconds:BEHIND_WORKERS_POLICY_V1.maximumSeconds,causes:[...BEHIND_WORKERS_POLICY_V1.causes]});
 for(const row of vectors.cases){
  let clock=0;const behind=new BehindWorkersV1(()=>clock);
  for(const [kind,worker,requester,cause,code,at] of row.steps as [string,string,string,string|null,string|null,number][]){clock=at;if(kind==="succeed")behind.succeed(worker,requester);else behind.refuse(worker,requester,cause!,code??undefined);}
  for(const ask of row.asks){clock=ask.at;expect([...behind.held(ask.requester,worker=>(ask.codes as Record<string,string>)[worker])],`${row.name} at ${ask.at}`).toEqual(ask.held);}
 }
});

test("a worker that left is forgotten for every requester",()=>{
 const behind=new BehindWorkersV1(()=>0);
 behind.refuse("m17","hub","implementation-behind","a");behind.refuse("m17","m02","implementation-behind","a");behind.forget("m17");
 expect([...behind.held("hub",()=>"a"),...behind.held("m02",()=>"a")]).toEqual([]);
});
