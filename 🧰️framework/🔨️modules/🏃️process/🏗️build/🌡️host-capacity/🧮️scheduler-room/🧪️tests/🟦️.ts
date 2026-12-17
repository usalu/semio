import {expect,test} from "bun:test";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import {readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import {hostSchedulerRoomV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,lightLane:fixture.lightLane});

test("the scheduler counts the budget and the spare memory exactly as the gate does (floor, light lane, charge)",()=>{
 for(const row of fixture.cases)expect(hostSchedulerRoomV1(policy,{totalMegabytes:row.totalMegabytes,availableMegabytes:row.availableMegabytes}),row.id).toEqual({budgetMegabytes:row.budgetMegabytes,spareMegabytes:row.spareMegabytes});
});
