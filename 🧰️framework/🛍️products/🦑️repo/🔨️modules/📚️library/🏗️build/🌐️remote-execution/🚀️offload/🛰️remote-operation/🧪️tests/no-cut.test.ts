/** ✂️ Contract: a requester whose replica publishes no live cut ends in the typed, schema-owned `no-cut` fault (en+de) that names the asked worker and the machine, and says why, instead of the bare "no worker could take the operation: no cut". */
import {expect,test} from "bun:test";
import {runRemoteOperationV1} from "../🔌️client/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const run=(target:Parameters<typeof runRemoteOperationV1>[0]["target"])=>runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target,budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{replica:{origin:"g1-server",cut:async()=>undefined,peers:async()=>[]}} as never});

test("no live replica cut ends in the typed no-cut fault naming the worker, the machine and the reason, in English and German",async()=>{
 expect(schema.policy.faults).toContain("no-cut");
 const outcome=await run({kind:"worker",name:"g1-m07"});
 expect(outcome.kind).toBe("fault");
 if(outcome.kind!=="fault")return;
 expect(outcome.fault.code).toBe("no-cut");
 for(const text of [outcome.fault.en,outcome.fault.de]){expect(text).toContain("g1-m07");expect(text).toContain("g1-server");expect(text).toContain("cut");expect(text).not.toContain("{");}
 expect(outcome.fault.en).toMatch(/older generation.*stale or missing/u);
 expect(outcome.fault.de).toMatch(/älteren Generation.*veraltet oder fehlt/u);
 expect(outcome.fault.en).not.toBe("no worker could take the operation: no cut");
});

test("an unnamed target says any",async()=>{
 const outcome=await run({kind:"any",capability:"tools",headroomMegabytes:0});
 expect(outcome.kind==="fault"&&outcome.fault.code).toBe("no-cut");
 expect(outcome.kind==="fault"&&outcome.fault.en).toContain("for any");
});
