/** 🧊️ Law test of the stale and unowned swap (2026-12-16: g1-m17 had its stage ended three times at `swap-ceiling` with 27.9 GB of stale swap, 3 to 8 percent of it ours, 0.5 MB/s swap-out and 3.4 GB available): the hard swap line holds only while the swap is live (swap-out, swap growth) or at least `memorySwapHardOwnedShareBasisPoints` of the backing memory is ours; the TypeScript law and the independent oracle agree on every case.
 * @see ../🪓️memory-safety/🐍️.py
 * @see ../../🌊️pressure/🟦️.ts (`memorySwapHardV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenDecisionV1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import cases from "./🔣️.json";

const run=(entry:(typeof cases.cases)[number])=>{
 const subjects=entry.subjects as unknown as readonly HostWardenSubjectV1[],safety=decideHostMemorySafetyV1(HOST_WARDEN_POLICY_V1,entry.host as unknown as HostWardenHostV1,subjects,{swapSustained:false,pending:new Map()}),applied=applyHostMemorySafetyV1(entry.decision as unknown as HostWardenDecisionV1,safety,subjects).decision;
 return JSON.parse(JSON.stringify({safety,applied:{level:applied.level,hold:applied.hold,trigger:applied.trigger,actions:applied.actions}}));
};
const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("../🪓️memory-safety/🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as readonly {safety:{terminate:readonly unknown[]}}[];
})();

test("the law equals the independent oracle on every case",()=>{
 cases.cases.forEach((entry,index)=>expect(run(entry),entry.name).toEqual(oracle[index] as never));
});

test("the hard swap line ends the refused script only while the swap is live or ours",()=>{
 cases.cases.forEach((entry,index)=>expect(oracle[index]!.safety.terminate.length>0,entry.name).toBe(entry.terminates));
});
