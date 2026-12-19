/** 🚪️ Contract: the holder of a decayed grant sees its resident set rise by its whole margin at a heartbeat and asks its reservation back through the in-place growth path: the row is rewritten with a restarted ramp (`upgradedAtMs`, `resumedAtMs`) and the charge is the whole reservation again, while a steady resident set decays the charge under the reservation and writes its measured rise into the sidecar.
 * @see ../🟦️.ts
 * @see ../../../📏️decision/🟦️.ts `hostRegrowMegabytesV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {chargedHostMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostGrantV1,type HostSampleV1} from "../../../🟦️.ts";
import decisionFixture from "../../🧫️fixtures/🔣️.json";

const elastic={warmupMilliseconds:1000,convergeMilliseconds:1000,minimumObservations:3,marginMinimumMegabytes:256,riseFactor:2,riseWindowMilliseconds:5000,curveKeepBasisPoints:2500,regrowBasisPoints:10000,classKeepBasisPoints:1500,planPeakKeepBasisPoints:8000};
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,elastic},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;

test("a steady resident set decays the charge, a rise by the whole margin asks the reservation back in place and restarts the ramp",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hcel-"));roots.push(directory);
 let level=500;
 const options:HostCapacityOptionsV1={directory,policy,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>level};
 await withHostCapacityV1(options,async handle=>{
  const row=join(directory,"grants",`${handle.id}.json`),stats=join(directory,"grants",`${handle.id}.stats`);
  await sleep(2400);
  const grant={...read(row),...read(stats)} as unknown as HostGrantV1;
  expect(grant.observedMegabytes).toBe(500);
  expect(chargedHostMegabytesV1(policy,grant,Date.now()),"a steady resident set is charged what it holds plus the floor margin").toBe(500+256);
  expect(grant.upgradedAtMs).toBeUndefined();
  level=1700;
  let after=read(row);
  for(let tries=0;tries<150&&after.upgradedAtMs===undefined;tries++){await sleep(20);after=read(row);}
  expect(after.upgradedAtMs,"the heartbeat that saw the rise asked for the reservation in place and the gate admitted it").toBeDefined();
  expect(after.reservedMegabytes).toBe(4000);
  expect(after.resumedAtMs,"the ramp restarted").toBe(after.upgradedAtMs);
  expect(chargedHostMegabytesV1(policy,{...after,...read(stats)} as unknown as HostGrantV1,after.resumedAtMs as number+10),"charged in full again while it ramps").toBe(4000);
  expect((read(stats) as {riseMegabytes?:number}).riseMegabytes,"the sidecar carries the measured rise").toBeGreaterThanOrEqual(1200);
 });
},20000);
