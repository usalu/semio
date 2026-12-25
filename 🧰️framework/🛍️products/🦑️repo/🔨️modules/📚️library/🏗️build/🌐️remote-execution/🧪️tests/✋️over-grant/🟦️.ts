import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {decideRemoteExecutionOverGrantV1,remoteExecutionOverGrantTextV1,type RemoteExecutionOverGrantSampleV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {superviseRemoteExecutionGrantV1} from "../../👷️worker/📏️task-memory/🟦️.ts";
import fixture from "./🔣️.json";

type Row=(typeof fixture.runs)[number];
const sample=(row:Row["samples"][number],strikes:number):RemoteExecutionOverGrantSampleV1=>({grantMegabytes:fixture.grantMegabytes,floorMegabytes:fixture.floorMegabytes,usedMegabytes:row.usedMegabytes,availableMegabytes:row.availableMegabytes,pressure:row.pressure as "normal"|"critical",strikes});

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
});

for(const run of fixture.runs)test(run.name,()=>{
 let strikes=0,stoppedAt:number|null=null;
 for(const [index,row] of run.samples.entries()){
  const verdict=decideRemoteExecutionOverGrantV1(sample(row,strikes));
  strikes=verdict.strikes;
  if(verdict.stop){stoppedAt=index;break;}
 }
 expect(stoppedAt).toBe(run.stoppedAt);
});

for(const run of fixture.runs)test(`supervised: ${run.name}`,async()=>{
 let index=-1,at:number|null=null,stops=0;
 const current=()=>run.samples[Math.min(index,run.samples.length-1)]!;
 const done=Promise.withResolvers<void>();
 const end=superviseRemoteExecutionGrantV1({grantMegabytes:fixture.grantMegabytes,intervalMilliseconds:5,usedMegabytes:()=>{index++;if(index>=run.samples.length){done.resolve();return undefined;}return current().usedMegabytes;},host:async()=>({availableMegabytes:current().availableMegabytes,floorMegabytes:fixture.floorMegabytes,pressure:current().pressure as "normal"|"critical"}),stop:()=>{stops++;at=index;done.resolve();}});
 await done.promise;
 end();
 expect<number|null>(at).toBe(run.stoppedAt);
 expect(stops).toBe(run.stoppedAt===null?0:1);
});

test("the stop names its numbers in both languages",()=>{
 const row=sample(fixture.runs[3]!.samples[0]!,0);
 for(const language of ["en","de"] as const)for(const number of [row.usedMegabytes,row.grantMegabytes,row.availableMegabytes,row.floorMegabytes])expect(remoteExecutionOverGrantTextV1(language,row)).toContain(String(number));
});
