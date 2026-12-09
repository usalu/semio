import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {scaleHostRequestV1} from "../../📐️estimates/🟦️.ts";
import library from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import live from "./🧫️fixtures/🔣️live-2026-12-09.json";

import {chargeLawsPolicyV1} from "../🪨️unit-peak/🧰️plain.ts";
const policy=readHostCapacityPolicyV1(chargeLawsPolicyV1(library.hostCapacity));

test("The command that waited 40 minutes with 1.8 GB spare is admitted: the least it accepts never exceeds what it asks",()=>{
 const waiter=live.waiters[0] as unknown as HostWaiterV1,host=live.host as unknown as HostSampleV1,grants=live.grants as unknown as HostGrantV1[];
 expect(waiter.request.minimumMegabytes!).toBeGreaterThan(waiter.request.fixedMegabytes);
 const now=host.atMs;
 expect(evaluateHostCapacityV1(policy,host,grants,[waiter],now).decisions[0]).toMatchObject({verdict:"admit"});
});

test("A scaled request never accepts less than it asks nor asks for less than it needs at least: the least stays within the total",()=>{
 for(const declared of [{fixed:1536,perJob:0,minimum:1024},{fixed:2048,perJob:0,minimum:2048},{fixed:512,perJob:256,minimum:2048},{fixed:900,perJob:0,minimum:undefined}])for(const ratio of [2000,5000,10000,20000]){
  const request={id:"aaaaaaaa1",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:declared.fixed,perJobMegabytes:declared.perJob,cpuPerJob:1,...declared.minimum===undefined?{}:{minimumMegabytes:declared.minimum}} as never;
  const scaled=scaleHostRequestV1(policy,request,ratio,28000);
  const total=scaled.fixedMegabytes+scaled.minimumJobs*scaled.perJobMegabytes;
  if(scaled.minimumMegabytes!==undefined)expect(scaled.minimumMegabytes,`${JSON.stringify(declared)} at ${ratio}`).toBeLessThanOrEqual(total);
 }
});

test("Any request that fits the free memory alone on a host is admitted, whatever least it declares",()=>{
 const host=live.host as unknown as HostSampleV1;
 for(const fixed of [256,670,1024,3000])for(const minimum of [undefined,128,670,1024,2048,6000]){
  const request={id:"aaaaaaaa1",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixed,perJobMegabytes:0,cpuPerJob:1,...minimum===undefined?{}:{minimumMegabytes:minimum}} as never;
  const verdict=evaluateHostCapacityV1(policy,{...host,availableMegabytes:12000},[],[{request,arrivedAtMs:host.atMs-2_400_000,pid:1}] as never,host.atMs).decisions[0]!;
  if((minimum??0)<=fixed)expect(verdict,`${fixed}/${minimum}`).toMatchObject({verdict:"admit"});
  else expect(verdict,`${fixed}/${minimum}: a least over the ask is clamped to the ask`).toMatchObject({verdict:"admit"});
 }
});
