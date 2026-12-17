import{expect,test}from"bun:test";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import{hostOutgrownFixedMegabytesV1,hostOutgrownPeakV1,hostTaughtFixedMegabytesV1,readHostCapacityPolicyV1,recordHostOutcomeV1,emptyHostEstimateStoreV1}from "../../🟦️.ts";
import fixture from "./🔣️.json";

/** 🎓️ A fixed-size command is admitted at what its class measured, and a danger cancel above the grant teaches the gate what the run held.
 * @see ./🔣️.json */
test("fixed commands are taught by measured peaks and by the cancels above their grant",()=>{
 const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=Date.now();
 for(const row of fixture.taught){
  let store=emptyHostEstimateStoreV1();
  for(const peak of row.peaks)store=recordHostOutcomeV1(policy,store,["command","command:dev"],{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:row.fixed,activeMilliseconds:60000,peakAtMilliseconds:5000,endedAtMs:now,keepPeak:true});
  expect(hostTaughtFixedMegabytesV1(policy,store,["command","command:dev"],row.fixed,now),row.name).toBe(row.expect);
 }
 for(const row of fixture.grown){
  let store=emptyHostEstimateStoreV1();
  for(const peak of row.peaks)store=recordHostOutcomeV1(policy,store,["command","command:dev"],{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:row.fixed,activeMilliseconds:60000,peakAtMilliseconds:5000,endedAtMs:now,keepPeak:true});
  expect(hostOutgrownFixedMegabytesV1(policy,store,["command","command:dev"],row.fixed,row.ceiling),row.name).toBe(row.expect);
 }
 for(const row of fixture.outgrown)expect(hostOutgrownPeakV1(row.cancels),row.name).toBe(row.expect);
});
