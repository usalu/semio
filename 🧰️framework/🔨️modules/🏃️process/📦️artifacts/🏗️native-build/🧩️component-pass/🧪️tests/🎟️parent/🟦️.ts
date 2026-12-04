import {expect} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {uptime} from "node:os";
import {join} from "node:path";
import {registerIsolatedBuildTestV1} from "../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {artifacts,runStub,stubCargo,stubWorkspace} from "../🎭️stub/🟦️.ts";
import type {GrantGrowthPortV1,GrowthHostV1} from "../../../🎟️admission/🟦️.ts";
import unitGrowthCase from "./🔣️.json";

for(const fleet of[false,true])registerIsolatedBuildTestV1(import.meta.path,fleet?"a fleet placement that fails runs the pass alone on the verified parent grant when no wider grant comes":"a first local final above the verified parent grant runs alone when no wider grant comes",{bodyMilliseconds:30000,scope:{kind:"body"}},async checkpoint=>{
 const grant=2048,peak=4096;
 const directory=mkdtempSync(join(artifacts,"pg-")),ledger=join(directory,"ledger"),id="native_pass_parent";
 mkdirSync(join(ledger,"grants"),{recursive:true});
 writeFileSync(join(ledger,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:2,cpu:2,reservedMegabytes:grant,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000}));
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:ledger,SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:2,cpu:2,memoryMegabytes:grant,fixedMegabytes:256,floorMegabytes:2048})};
 const cargo=stubCargo(directory),pass={...stubWorkspace(directory,".",["component-a"],"release"),id:"release-00"};
 let failure:unknown;
 try{
  await runStub(directory,{version:1,passes:[pass]},cargo,{
   environment,
   parentGrowth:async()=>undefined,
   localJobs:{maximum:1,peakMegabytes:()=>peak,sample:async()=>({availableMegabytes:16000,ownedMegabytes:0,pressure:"normal"})},
   ...fleet?{fleetJobs:async()=>({jobs:2,local:1,remote:1,reason:"fleet-all" as const}),fleetSlots:async()=>1}:{},
  },"fleet-fallback");
 }catch(error){failure=error;}
 const calls=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line));
 expect(calls.filter(row=>row.at!==undefined)).toHaveLength(fleet?2:1);
 expect(failure).toBeInstanceOf(Error);
 expect(String((failure as Error).message)).not.toMatch(/Component build needs/u);
 checkpoint();
 throw failure;
},/Native build failed/u);

registerIsolatedBuildTestV1(import.meta.path,"one local compiler can start a shared pass under broker-controlled unit growth",{bodyMilliseconds:30000,scope:{kind:"body"}},async checkpoint=>{
 const {parentMiB:grant,wholePassMiB:peak,packages,cargoInvocations}=unitGrowthCase,directory=mkdtempSync(join(artifacts,"pu-")),ledger=join(directory,"ledger"),id="native_pass_unit_growth";
 mkdirSync(join(ledger,"grants"),{recursive:true});
 writeFileSync(join(ledger,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:grant,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000}));
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:ledger,SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:1,cpu:1,memoryMegabytes:grant,fixedMegabytes:256,floorMegabytes:2048})};
 const cargo=stubCargo(directory),pass={...stubWorkspace(directory,".",packages,"prototype"),id:"prototype-00"};
 const result=await runStub(directory,{version:1,passes:[pass]},cargo,{
  environment,tokens:1,localJobs:{maximum:1,peakMegabytes:()=>peak},
  parentGrowth:async()=>{throw Error("Whole-pass growth requested");},
  serialCompilerGrowth:{local:()=>undefined,fleet:()=>undefined,acquire:async()=>{throw Error("The compile stub requested unit growth");}},
 });
 expect(result.staged).toHaveLength(packages.length);
 const calls=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line));
 const oracle=new Database(":memory:");
 try{
  const count=oracle.query("select count(*) as invocations from json_each(?1) where json_type(value,'$.at')='integer'").get(JSON.stringify(calls)) as {invocations:number};
  expect(calls.filter(row=>row.at!==undefined)).toHaveLength(count.invocations);
  expect(count.invocations).toBe(cargoInvocations);
 }finally{oracle.close();}
 checkpoint();
});

registerIsolatedBuildTestV1(import.meta.path,"final-only single pass starts under verified parent without whole-pass growth or fleet jobserver tokens",{bodyMilliseconds:30000,scope:{kind:"body"}},async checkpoint=>{
 const {parentMiB:grant,wholePassMiB:peak,packages,cargoInvocations}=unitGrowthCase,directory=mkdtempSync(join(artifacts,"pf-")),ledger=join(directory,"ledger"),id="native_finals_unit_growth";
 mkdirSync(join(ledger,"grants"),{recursive:true});
 writeFileSync(join(ledger,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:grant,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000}));
 const environment={SEMIO_OFFLOAD:"finals",SEMIO_HOST_CAPACITY_DIRECTORY:ledger,SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:1,cpu:1,memoryMegabytes:grant,fixedMegabytes:256,floorMegabytes:2048})};
 const cargo=stubCargo(directory),pass={...stubWorkspace(directory,".",packages,"prototype"),id:"prototype-00"};let fleetQueries=0;
 const result=await runStub(directory,{version:1,passes:[pass]},cargo,{environment,tokens:1,localJobs:{maximum:1,peakMegabytes:()=>peak},parentGrowth:async()=>{throw Error("Whole-pass growth requested");},unitGrowth:{local:()=>undefined,fleet:()=>undefined,acquire:async()=>{throw Error("Unexpected unit growth");}},fleetJobs:async()=>{fleetQueries++;return {jobs:4,local:1,remote:3,reason:"fleet-all" as const};}});
 expect(result.staged).toHaveLength(packages.length);expect(fleetQueries).toBe(0);
 const calls=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line));expect(calls.filter(row=>row.at!==undefined)).toHaveLength(cargoInvocations);
 checkpoint();
});

registerIsolatedBuildTestV1(import.meta.path,"a compiler unit above the parent grant of a shared pass asks the host to grow the grant instead of being refused",{bodyMilliseconds:30000,scope:{kind:"body"}},async checkpoint=>{
 const {parentMiB:grant}=unitGrowthCase,directory=mkdtempSync(join(artifacts,"pu-")),ledger=join(directory,"ledger"),id="native_pass_unit_above";
 mkdirSync(join(ledger,"grants"),{recursive:true});
 writeFileSync(join(ledger,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:2,cpu:2,reservedMegabytes:grant,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000}));
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:ledger,SEMIO_HOST_CAPACITY_GRANT:id,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:2,cpu:2,memoryMegabytes:grant,fixedMegabytes:256,floorMegabytes:2048})};
 const host:GrowthHostV1={origin:"parent-grant-test",totalMegabytes:32768,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000,availableMegabytes:20000};
 const asks:Parameters<GrantGrowthPortV1["acquire"]>[0][]=[],unitGrowth:GrantGrowthPortV1={local:()=>host,fleet:()=>[],acquire:async ask=>{asks.push(ask);return{granted:true,release:()=>undefined};}};
 const cargo=stubCargo(directory),pass={...stubWorkspace(directory,".",["component-a"],"release"),id:"release-00"};
 let failure:unknown;
 try{
  await runStub(directory,{version:1,passes:[pass]},cargo,{environment,unitGrowth,parentGrowth:async()=>undefined,localJobs:{maximum:1,peakMegabytes:()=>1024,sample:async()=>({availableMegabytes:16000,ownedMegabytes:0,pressure:"normal"})}},"unit-grant");
 }catch(error){failure=error;}
 const reply=readFileSync(cargo.calls,"utf8").trim().split("\n").map(line=>JSON.parse(line)).find(row=>row.reply)?.reply;
 expect(reply).toMatchObject({op:"verdict"});
 expect(asks).toHaveLength(1);
 expect(asks[0]!.extraMegabytes).toBeGreaterThan(0);
 expect(failure).toBeInstanceOf(Error);
 checkpoint();
 throw failure;
},/Native build failed/u);
