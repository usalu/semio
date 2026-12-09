import{expect,test}from"bun:test";
import buildPolicy from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import{hostFloorMegabytesV1,readHostCapacityPolicyV1}from "../../../🟦️.ts";
import{hostWardenMemoryPolicyV1}from "../../🟦️.ts";

/** 🧱️ Admission and the warden share one number: the free-memory floor of the gate is the line below which the warden counts memory as low, so work the gate admits is never work the warden ends for low memory.
 * @see ../../🟦️.ts (`hostWardenMemoryPolicyV1`) */
test("the admission floor is the memory line of the warden on every host size",()=>{
 const gate=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
 expect(hostWardenMemoryPolicyV1(gate).memoryLowAvailableBasisPoints).toBe(gate.memory.floorBasisPoints);
 expect(hostFloorMegabytesV1(gate,{totalMegabytes:16384})).toBe(Math.floor(16384*hostWardenMemoryPolicyV1(gate).memoryLowAvailableBasisPoints/10000));
 const different={...gate,memory:{...gate.memory,floorBasisPoints:2300}};
 expect(hostWardenMemoryPolicyV1(different).memoryLowAvailableBasisPoints).toBe(2300);
});
