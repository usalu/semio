import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostSampleV1} from "../../🟦️.ts";
import decision from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...decision.policy,wait:{...decision.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const until=async(check:()=>boolean)=>{for(let i=0;i<200&&!check();i++)await sleep(5);expect(check()).toBe(true);};

test("a later completed heartbeat cannot be replaced by an older observation or resurrect a released grant",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"host-order-")),pending:((value:number|null)=>void)[]=[],db=new Database(":memory:");
 try{
  const oracle=db.query("select value from (select 1 as sequence, ?1 as value union all select 2, ?2) order by sequence desc limit 1").get(fixture.older,fixture.newer) as {value:number};
  expect(oracle.value).toBe(fixture.expected);
  let row="",stats="";
  await withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:()=>new Promise(resolve=>pending.push(resolve))},async handle=>{
   row=join(directory,"grants",`${handle.id}.json`);stats=join(directory,"grants",`${handle.id}.stats`);
   await until(()=>pending.length>=2);
   pending[1]!(fixture.newer);await until(()=>existsSync(stats));
   pending[0]!(fixture.older);await sleep(10);
   expect(JSON.parse(readFileSync(row,"utf8")).observedMegabytes).toBe(oracle.value);
   expect(JSON.parse(readFileSync(stats,"utf8"))).toMatchObject({peakMegabytes:fixture.expected,observations:fixture.observations});
  });
  for(const resolve of pending.slice(2))resolve(3000);
  await sleep(10);
  expect(existsSync(row)).toBe(false);expect(existsSync(stats)).toBe(false);
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});
