/** 🚀️ Contract: a cargo request whose units may leave the host (`offloadable`) is admitted with its reduced start at once; the same request that may not leave waits for the head-of-line time. The unit of 5419 MB of the gis_native_load test binary never keeps the door waiting for memory the host cannot give. Equal to an independent Python model.
 * @see ./🐍️relaxed.py */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{pinnedBuildPolicyV1 as buildPolicy}from"../📌️policy/🟦️.ts";
import{decideHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostRequestV1,type HostSampleV1}from"../../📏️decision/🟦️.ts";
import{boundCargoRequestV1,cargoOffloadAllowedV1}from"../../🦀️cargo-grant/🟦️.ts";
import vectors from"./🧫️cases.json"with{type:"json"};

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=1_000_000_000,total=16384;
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:100,openFilesMaximum:100000,attachedImages:null,compressedMegabytes:0} as HostSampleV1);
const holder:HostGrantV1={id:"gis",operation:"run-many",jobs:1,cpu:1,reservedMegabytes:4700,admittedAtMs:now-600000,observedMegabytes:4700,pid:100,bootAtMs:0,label:"run-many"} as HostGrantV1;
const cargo=(offloadable:boolean):HostRequestV1=>({id:"cargo-1",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:5419,cpuPerJob:1,minimumMegabytes:vectors.minimumMegabytes,floorMegabytes:vectors.floorMegabytes,...offloadable?{offloadable:true}:{}} as HostRequestV1);

test("an offloadable cargo request takes its reduced start at once, equal to the model",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️relaxed.py")],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as boolean[];
 vectors.cases.forEach((row,at)=>{
  const decision=decideHostCapacityV1(policy,host(row.available),[holder],[{arrivedAtMs:now-row.waited,pid:501,startMs:1,request:cargo(row.offloadable)}],now).decisions.find(item=>item.id==="cargo-1")!;
  expect(decision.verdict==="admit",`${row.name}: ${JSON.stringify(decision)}`).toBe(expected[at]);
  if(expected[at])expect(decision.reservedMegabytes,row.name).toBeLessThan(vectors.minimumMegabytes);
 });
});

test("the cargo bound marks a reduced start offloadable only under an offload mode",()=>{
 const base={fixedMegabytes:1024,perJobMegabytes:1088,preferredJobs:1,minimumJobs:1};
 expect(cargoOffloadAllowedV1({})).toBe(true);expect(cargoOffloadAllowedV1({SEMIO_OFFLOAD:"pin:g1-server"})).toBe(true);expect(cargoOffloadAllowedV1({SEMIO_OFFLOAD:"never"})).toBe(false);
 expect(boundCargoRequestV1(base,65536,5419,"test",true)).toMatchObject({offloadable:true,unitPeakMegabytes:5419});
 expect((boundCargoRequestV1(base,65536,5419,"test",false) as {offloadable?:true}).offloadable).toBeUndefined();
});
