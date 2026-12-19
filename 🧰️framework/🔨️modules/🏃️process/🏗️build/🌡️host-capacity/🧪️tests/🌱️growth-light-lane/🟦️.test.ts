/** 🌱️ Contract: the growth request of a running cargo grant that names no parent (label `unit-growth`) is a small request of the light lane: with an idle lane and room for it, it is admitted at once (the 729 MB request of 2026-12-11 that waited more than five minutes behind 785 MB of spare memory), and the native gate accepts that verdict as an admission.
 * @see ../../📏️decision/🟦️.ts (`hostLightLaneV1`)
 * @see ../../📏️decision/🧪️tests/native-cases.json
 * @see ../../🎫️gate/🚪️selection/policy.rs (`pick`) */
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import fixture from "../../📏️decision/🧪️tests/native-cases.json";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),scenario=fixture.scenarios.find(row=>row.name.startsWith("an unparented 729 MB growth"))!,now=fixture.now;
const decide=(label:string)=>{
 const host={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:null,...scenario.host} as never;
 const grants=scenario.grants.map((row,at)=>({pid:at+10,bootAtMs:0,jobs:1,cpu:1,admittedAtMs:now-row.age,arrivedAtMs:now-row.age,...row,age:undefined})) as never;
 const waiters=scenario.requests.map((row,at)=>({pid:at+30,arrivedAtMs:now-2,request:{operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,perJobMegabytes:0,cpuPerJob:1,...row,label}})) as never;
 return evaluateHostCapacityV1(policy,host,grants,waiters,now);
};

test("an unparented growth that fits the idle light lane is admitted with the reason light-lane",()=>{
 const evaluation=decide("unit-growth");
 expect(evaluation.decisions).toEqual([{id:"native-growth-live",verdict:"admit",jobs:1,reservedMegabytes:729,reason:"light-lane"}]);
});

test("the same growth naming its live parent is admitted by the room it fits in",()=>{
 const evaluation=decide("unit-growth:native-cargo");
 expect(evaluation.decisions[0]).toMatchObject({verdict:"admit",reservedMegabytes:729,reason:"fits"});
});
