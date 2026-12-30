import {describe,expect,it,test} from "bun:test";
import {createTestKit,testDependencies} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️ticket-owned-browser-host-staging/🧰️test-kit/🟦️.ts";

test("the authored dev bridge kit offers its exact funded source",async()=>{
 const gated=Object.assign((...args:Parameters<typeof it>)=>it(...args),{runIf:(condition:boolean)=>condition?it:it.skip});const kit=createTestKit({describe,expect,it:gated} as never,testDependencies,{directory:import.meta.dirname,url:import.meta.url}),bridge=await kit.generatedBridge(kit.retainedGuestSource());
 try{const api=await bridge.activate(1n);expect(typeof api.originalSource.operation).toBe("bigint");const closed=await api.closeOriginal();expect(closed.sourceClosed).toBe(true);expect(closed.operation).toBe(api.originalSource.operation);expect(bridge.receipts.length).toBeGreaterThan(0)}finally{bridge.dispose()}
});
