import {expect, test} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import neutral from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {decideHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1} from "../../📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1({...neutral.policy,memory:{...neutral.policy.memory,
 floorBasisPoints:0,floorMinimumMegabytes:1000,floorMaximumMegabytes:1000,budgetBasisPoints:8000,
 interactiveReserveBasisPoints:0,interactiveReserveMinimumMegabytes:0}});
const host=fixture.host as HostSampleV1;
const grant=(index:number,change:string,bookings?:readonly number[]):HostGrantV1=>{
 const owner={...fixture.owner,...change==="birth"?{startMs:5500}:{},...change==="boot"?{bootAtMs:1500}:{}};
 const observedMegabytes=fixture.readings[index]!;
 const observedTree={...owner,megabytes:observedMegabytes,scope:change==="scope"?fixture.otherScope:fixture.scope};
 return {id:"held-"+index,operation:"command",jobs:1,cpu:1,reservedMegabytes:bookings?.[index]??1000,retainReservation:bookings!==undefined,
  admittedAtMs:10000,observedMegabytes,...owner,...change==="unknown"?{}:{observedTree}} as HostGrantV1;
};

for(const row of fixture.cases)test(row.name,()=>{
 const bookings="bookings" in row?row.bookings:undefined;
 const grants=[grant(0,"same",bookings),grant(1,row.second,bookings)];
 const hostFacts=withUnmanagedHostV1(host,grants);
 expect(hostFacts.unmanagedMegabytes).toBe(row.unmanaged);
 const actual=decideHostCapacityV1(policy,hostFacts,grants,[],host.atMs);
 expect([actual.headroomMegabytes,actual.reachableMegabytes,actual.unrealizedMegabytes]).toEqual([row.headroom,row.drained,row.unrealized]);
});
