/** 🏡️ Contract: the request and booking of a resident graph reservation accept exactly the cases of the language-neutral fixture the Rust run request is tested against.
 * @see ../../📏️decision/🧭️run/🧪️tests/graph-paid.json
 * @see ../../📏️decision/🟦️.ts `graphPlanRequestV1` */
import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import cases from "../../📏️decision/🧭️run/🧪️tests/graph-paid.json";
import {graphPlanBookingV1,graphPlanRequestV1,readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const amount=(value:number|null)=>value??undefined;

test("graph plan bookings accept only what the sizing allows, as the shared cases say",()=>{
 for(const row of cases){
  const sizing={wantedMegabytes:row.asked,minimumMegabytes:amount(row.minimum),floorMegabytes:amount(row.floor),queuedSinceMs:amount(row.since),expectedMilliseconds:amount(row.expectedMs)};
  let accepted=true;
  try{graphPlanBookingV1(policy,"graph-1234",sizing,16384,row.paid);}catch{accepted=false;}
  expect(accepted,row.name).toBe(row.accepted);
  if("label" in row)expect(graphPlanRequestV1("graph-1234",sizing).label).toBe(row.label);
 }
});

test("a graph plan request is one retained interactive job that carries the optional sizing",()=>{
 const request=graphPlanRequestV1("graph-1234",{wantedMegabytes:6144,minimumMegabytes:3072,floorMegabytes:2048,queuedSinceMs:5,expectedMilliseconds:60000});
 expect(request).toEqual({id:"graph-1234",operation:"graph-plan",label:"graph-plan",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:6144,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,minimumMegabytes:3072,floorMegabytes:2048,queuedSinceMs:5,expectedMilliseconds:60000});
 expect(graphPlanBookingV1(policy,"graph-1234",{wantedMegabytes:6144,minimumMegabytes:3072,floorMegabytes:2048},16384,2048)).toMatchObject({id:"graph-1234",jobs:1,cpu:1,memoryMegabytes:2048,fixedMegabytes:0});
});
