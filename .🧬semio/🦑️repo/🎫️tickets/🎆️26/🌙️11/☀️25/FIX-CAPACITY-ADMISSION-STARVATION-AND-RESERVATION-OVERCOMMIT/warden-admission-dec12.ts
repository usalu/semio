/** 🛡️ Verify worker gate behavior with a controlled warden and a SQLite expectation. */
import assert from "node:assert/strict";
import {existsSync,mkdtempSync,readdirSync,rmSync} from "node:fs";
import {resolve,join} from "node:path";
import {Database} from "bun:sqlite";
import cases from "./warden-admission-dec12.json";

const [host]=process.argv.slice(2);
const source=resolve(host),generated=import.meta.dir;
const gate=join(source,"🎫️gate","🟦️.ts");
const {withHostCapacityV1}=await import(gate);
const {hostFloorMegabytesV1,readHostCapacityPolicyV1,hostWaitDeadlineMillisecondsV1}=await import(join(source,"📏️decision","🟦️.ts"));
const base=await Bun.file(join(source,"🧪️tests","🧫️fixtures","🔣️.json")).json();
const policy=readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,deadlineBatchMilliseconds:300000,pollMilliseconds:10,sampleMaximumAgeMilliseconds:0}});
const db=new Database(":memory:");
const oracle=db.query("select case when ? > ? then 'memoryNeverFits' when ? * ? >= ? then 'memoryWardenWaitedOut' else 'admitted' end as verdict");
let failures=0;
for(const row of cases){
 const directory=mkdtempSync(join(generated,"warden-probe-"));
 const abort=new AbortController(),timer=setTimeout(()=>abort.abort(),2400);
 try{
  let clock=Date.now(),polls=0,body=0,verdict;
  const shape={version:1,platform:"darwin",cores:16,totalMegabytes:16384,availableMegabytes:15000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:8000,openFilesMaximum:245760,attachedImages:0};
  const ceiling=Math.floor((shape.totalMegabytes-hostFloorMegabytesV1(policy,shape))*policy.memory.budgetBasisPoints/10000);
  const deadline=hostWaitDeadlineMillisecondsV1(policy,"batch");
  assert.equal(oracle.get(row.minimum,ceiling,row.heldPolls,row.elapsedPerPoll,deadline).verdict,row.expected);
  try{
   verdict=await withHostCapacityV1({
    directory,policy,now:()=>clock,environment:{LANG:"en_US.UTF-8"},write:()=>{},observe:async()=>null,descends:()=>false,
    request:{id:"warden-"+row.name,operation:"command",priority:"batch",fixedMegabytes:row.minimum,minimumMegabytes:row.minimum,perJobMegabytes:0,minimumJobs:1,preferredJobs:1,cpuPerJob:1},
    control:{signal:abort.signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},
    sample:async()=>{polls++;clock+=row.elapsedPerPoll;return {host:{...shape,atMs:clock-1},swappedOutMegabytes:0};},
    warden:()=>polls<=row.heldPolls?{hold:true,atMs:clock,level:"danger",guardMegabytes:4096,host:{availableMegabytes:1024}}:null,
   },async()=>{body++;return "admitted";});
  }catch(error){verdict=error.refusal??error.message;}
  const queue=join(directory,"queue"),remaining=existsSync(queue)?readdirSync(queue).length:0;
  console.log(JSON.stringify({name:row.name,verdict,expected:row.expected,body,remaining,polls}));
  if(verdict!==row.expected||body!==row.body||remaining!==0)failures++;
 }finally{clearTimeout(timer);rmSync(directory,{recursive:true,force:true});}
}
db.close();
process.exitCode=Number(failures>0);
