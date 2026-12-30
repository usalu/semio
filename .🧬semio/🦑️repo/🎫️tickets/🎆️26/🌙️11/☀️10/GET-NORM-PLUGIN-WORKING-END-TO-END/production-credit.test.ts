import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
const root=resolve(import.meta.dir,"🗑️generated");
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
test("the default heartbeat atomically publishes the attached process and its total",async()=>{
 mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"process-proof-"));
 const policy=readHostCapacityPolicyV1({...fixture.policy,wait:{...fixture.policy.wait,pollMilliseconds:10,heartbeatMilliseconds:30,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const host={version:1 as const,atMs:0,platform:process.platform as "darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 try{await withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})},async handle=>{
  const path=join(directory,"grants",handle.id+".stats");writeFileSync(join(directory,"grants",handle.id+".attached"),process.pid+"\n");
  let stats:any;for(let i=0;i<200;i++){if(existsSync(path)){stats=JSON.parse(readFileSync(path,"utf8"));if(stats.processObservation?.processes.some((row:any)=>row.pid===process.pid))break;}await sleep(20);}
  const proof=stats.processObservation;expect(proof.pid).toBe(process.pid);expect(proof.processes.some((row:any)=>row.pid===process.pid&&row.startMs>0&&row.bootAtMs===proof.bootAtMs)).toBe(true);expect(proof.megabytes).toBeGreaterThanOrEqual(proof.processes.reduce((sum:number,row:any)=>sum+row.megabytes,0));
  const {readGrants}=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
  const grant=readGrants(directory,Date.now(),policy,undefined,control.signal,false).find(row=>row.id===handle.id)!;expect(grant.processObservation).toEqual(proof);expect(grant.observedMegabytes).toBe(proof.megabytes);
 });}finally{rmSync(directory,{recursive:true,force:true});}
},10000);

test("two live grants count an attached process once and preserve the payer",async()=>{
 mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"process-overlap-"));const worker=Bun.spawn(["repo","tools","exec","--light","bun","--","-e","setTimeout(()=>{},1000)"],{stdout:"ignore",stderr:"ignore",env:{...process.env,SEMIO_REPO_SELF_REINSTALL:"off"}});
 const policy=readHostCapacityPolicyV1({...fixture.policy,wait:{...fixture.policy.wait,pollMilliseconds:10,heartbeatMilliseconds:30,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const host={version:1 as const,atMs:0,platform:process.platform as "darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 const options={directory,policy,control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})};
 const request=(operation:string,label?:string)=>({id:newHostCapacityIdV1(),operation,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,...label?{label}:{}});
 try{await withHostCapacityV1({...options,request:request("command")},async payer=>{
  writeFileSync(join(directory,"grants",payer.id+".attached"),worker.pid+"\n");
  await withHostCapacityV1({...options,request:request("interactive-service","graph-service")},async service=>{
   const {readGrants}=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
   const {observedTreeTotalsV1,observedTreeCreditsV1}=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🟦️.ts");
   let rows:any[]=[];for(let i=0;i<200;i++){rows=readGrants(directory,Date.now(),policy,undefined,control.signal,false).filter(row=>[payer.id,service.id].includes(row.id));if(rows.length===2&&rows.every(row=>row.processObservation?.processes.some((p:any)=>p.pid===worker.pid)))break;await sleep(20);}
   expect(rows.length).toBe(2);const paid=rows.find(row=>row.id===payer.id),serving=rows.find(row=>row.id===service.id);const amount=(row:any)=>row.processObservation.processes.find((p:any)=>p.pid===worker.pid).megabytes;const overlap=Math.min(amount(paid),amount(serving));expect(overlap).toBeGreaterThan(0);expect(observedTreeTotalsV1(rows)).toBe(paid.observedMegabytes+serving.observedMegabytes-overlap);
   const resident=observedTreeCreditsV1(rows,row=>row.reservedMegabytes);expect(resident.get(paid)??paid.observedMegabytes).toBe(paid.observedMegabytes);expect(resident.get(serving)).toBe(serving.observedMegabytes-overlap);
  });
 });}finally{await worker.exited;rmSync(directory,{recursive:true,force:true});}
},10000);

test("failed sampling is published conservatively and cleared by a later successful sample",async()=>{
 mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"failed-footprint-"));let value:number|null=null;
 const policy=readHostCapacityPolicyV1({...fixture.policy,wait:{...fixture.policy.wait,pollMilliseconds:10,heartbeatMilliseconds:30,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const host={version:1 as const,atMs:0,platform:process.platform as "darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 try{await withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>value},async handle=>{
  const {readGrants}=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");const read=()=>readGrants(directory,Date.now(),policy,undefined,control.signal,false).find(row=>row.id===handle.id);
  for(let i=0;i<200&&!read()?.footprintUnknown;i++)await sleep(20);expect(read()?.footprintUnknown).toBe(true);expect(read()?.observedMegabytes).toBeNull();
  value=100;for(let i=0;i<200&&(read()?.footprintUnknown||read()?.observedMegabytes!==100);i++)await sleep(20);expect(read()?.footprintUnknown).toBeUndefined();expect(read()?.observedMegabytes).toBe(100);
  value=null;for(let i=0;i<200&&!read()?.footprintUnknown;i++)await sleep(20);expect(read()?.footprintUnknown).toBe(true);expect(read()?.observedMegabytes).toBeNull();expect(read()?.observedTree).toBeUndefined();expect(read()?.processObservation).toBeUndefined();
 });}finally{rmSync(directory,{recursive:true,force:true});}
},10000);

test("failure of an attached worker sample is not counted as zero",async()=>{
 mkdirSync(root,{recursive:true});const directory=mkdtempSync(join(root,"failed-attached-"));let workerValue:number|null=null;const worker=999999;
 const policy=readHostCapacityPolicyV1({...fixture.policy,wait:{...fixture.policy.wait,pollMilliseconds:10,heartbeatMilliseconds:30,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const host={version:1 as const,atMs:0,platform:process.platform as "darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
 try{await withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:async pid=>pid===worker?workerValue:100},async handle=>{
  const {readGrants}=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");const read=()=>readGrants(directory,Date.now(),policy,undefined,control.signal,false).find(row=>row.id===handle.id);
  writeFileSync(join(directory,"grants",handle.id+".attached"),worker+"\n");for(let i=0;i<200&&!read()?.footprintUnknown;i++)await sleep(20);expect(read()?.footprintUnknown).toBe(true);expect(read()?.observedMegabytes).toBeNull();
  workerValue=77;for(let i=0;i<200&&(read()?.footprintUnknown||read()?.observedMegabytes!==177);i++)await sleep(20);expect(read()?.footprintUnknown).toBeUndefined();expect(read()?.observedMegabytes).toBe(177);
 });}finally{rmSync(directory,{recursive:true,force:true});}
},10000);
