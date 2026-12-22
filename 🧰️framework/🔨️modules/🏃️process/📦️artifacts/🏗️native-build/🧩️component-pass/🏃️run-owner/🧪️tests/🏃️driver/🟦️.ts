/** 🏃️ Contract: a warm driver run ends, whether it succeeds or fails, with only its report folder and an ended owner record left, and keeps its outputs alive until the consuming continuation returns.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {mkdtempSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {NATIVE_BUILD_DRIVER_POLICY_V1} from "../../../🟦️.ts";
import {artifacts,stubCargo,stubWorkspace,runStub} from "../../../🧪️tests/🎭️stub/🟦️.ts";
import {readRunOwnerV1,runOwnerStateV1} from "../../🟦️.ts";

const policy=NATIVE_BUILD_DRIVER_POLICY_V1;
const observe=(seen:{entries:string[][];states:string[]})=>({held}:{held:{root:string}})=>{
 const runs=join(held.root,"cache",policy.warmRoot);
 for(const name of readdirSync(runs)){
  seen.entries.push(readdirSync(join(runs,name)).sort());
  seen.states.push(runOwnerStateV1(readRunOwnerV1(join(runs,name))));
 }
};

test("a successful warm run keeps only its report and an ended owner record",async()=>{
 const root=mkdtempSync(join(artifacts,"o-")),cargo=stubCargo(root),pass=stubWorkspace(root,"hub",["comp-a"],"release"),seen={entries:[] as string[][],states:[] as string[]};
 await runStub(root,{version:1,passes:[pass]},cargo,{},"ok",observe(seen));
 expect(seen.entries).toEqual([["owner.json","r"]]);
 expect(seen.states).toEqual(["settled"]);
});

test("a warm run keeps its owner and work live until its consumer settles",async()=>{
 const root=mkdtempSync(join(artifacts,"o-")),cargo=stubCargo(root),pass=stubWorkspace(root,"hub",["comp-a"],"release"),seen={entries:[] as string[][],states:[] as string[]};
 let during:string[]=[];
 await runStub(root,{version:1,passes:[pass]},cargo,{maximumObservationBytes:1_048_576,consume:async outcome=>{during=readdirSync(outcome.generation.root).sort();expect(runOwnerStateV1(readRunOwnerV1(outcome.generation.root))).toBe("live");expect(during).toEqual(expect.arrayContaining(["l","owner.json","r","w"]));}},"ok",observe(seen));
 expect(during.length).toBeGreaterThan(0);
 expect(seen.entries).toEqual([["owner.json","r"]]);
 expect(seen.states).toEqual(["settled"]);
});
