import {test,expect} from "bun:test";
import {decideHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import neutral from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/👁️observed-tree/🔣️.json";
test("attached worker counted by two independent roots",()=>{
 const policy=readHostCapacityPolicyV1({...neutral.policy,memory:{...neutral.policy.memory,floorBasisPoints:0,floorMinimumMegabytes:1000,floorMaximumMegabytes:1000,budgetBasisPoints:8000,interactiveReserveBasisPoints:0,interactiveReserveMinimumMegabytes:0}}),host=fixture.host;
 const grant=(id:string,pid:number,observedMegabytes:number,reservedMegabytes:number)=>({id,pid,bootAtMs:1000,startMs:5000,operation:"command",jobs:1,cpu:1,reservedMegabytes,admittedAtMs:10000,observedMegabytes});
 const overlap=[grant("run",55255,3722,2459),grant("service",70156,3194,1536)],exclusive=[grant("run",55255,1322,2459),overlap[1]!];
 const evaluate=(rows:any[])=>{const facts=withUnmanagedHostV1(host as any,rows as any);const result=decideHostCapacityV1(policy,facts,rows as any,[],host.atMs);return {unmanaged:facts.unmanagedMegabytes,headroom:result.headroomMegabytes,reachable:result.reachableMegabytes,unrealized:result.unrealizedMegabytes};};
 const actual=evaluate(overlap),corrected=evaluate(exclusive);console.log(JSON.stringify({actual,corrected}));expect(actual).not.toEqual(corrected);
});
