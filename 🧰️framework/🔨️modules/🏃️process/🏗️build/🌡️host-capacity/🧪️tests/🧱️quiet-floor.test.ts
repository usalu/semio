/** 🧱️ Contract: a forecast-quiet run never reserves less than its graph read needs live below the soft share of its grant, and the declared repository policy keeps that floor.
 * @see ./🧱️quiet-floor/🧪️vectors.json
 * @see ../🌦️forecast/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {forecastHostQuietV1,readHostCapacityPolicyV1,recordHostForecastV1,type HostEstimateStoreV1} from "../🟦️.ts";
import decisionFixture from "./🧫️fixtures/🔣️.json";
import vectors from "./🧱️quiet-floor/🧪️vectors.json";

const here=import.meta.dir,root=join(here,"../../../../../.."),footprint=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🧬️schema/🔣️.json"),repository=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json");
const policyWith=(floor:number|undefined)=>readHostCapacityPolicyV1({...decisionFixture.policy,estimates:{...decisionFixture.policy.estimates,quietReferenceMegabytes:vectors.quietReferenceMegabytes,quietMaximumMegabytes:vectors.quietMaximumMegabytes,quietFollowUpMilliseconds:0,...floor===undefined?{}:{quietMinimumMegabytes:floor}}});
const learned=(peak:number,floor:number|undefined)=>{
 const policy=policyWith(floor),at=Date.now();
 let store:HostEstimateStoreV1={version:1,classes:{}} as unknown as HostEstimateStoreV1;
 for(let index=0;index<4;index++)store=recordHostForecastV1(policy,store,"leaf",{executed:false,peakMegabytes:peak,activeMilliseconds:1000,peakAtMilliseconds:500,endedAtMs:at-1000*(index+1)});
 return forecastHostQuietV1(policy,store,"leaf",at);
};

test("the least quiet reservation carries the graph read below the soft share of its grant, equal to the Python model, and the repository policy declares it",()=>{
 const oracle=spawnSync("python3",["-I",join(here,"🧱️quiet-floor/🐍️.py"),join(here,"🧱️quiet-floor/🧪️vectors.json"),footprint],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const least=Number(oracle.stdout.trim()),declared=JSON.parse(readFileSync(repository,"utf8")).hostCapacity.estimates;
 expect(declared.quietMinimumMegabytes).toBeGreaterThanOrEqual(least);
 expect(declared.quietMinimumMegabytes).toBeLessThanOrEqual(declared.quietMaximumMegabytes);
});

test("a quiet run that peaked below the floor reserves the floor and one that peaked above it keeps its learned size",()=>{
 for(const run of vectors.runs){
  const without=learned(run.peakMegabytes,undefined),floored=learned(run.peakMegabytes,run.floorMegabytes);
  expect(floored.quiet,run.name).toBe(true);
  expect(floored.megabytes,run.name).toBe(Math.max(run.floorMegabytes,without.megabytes));
  if(run.peakMegabytes<run.floorMegabytes)expect(without.megabytes,run.name).toBeLessThan(run.floorMegabytes);
 }
});
