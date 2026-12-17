/** 💥️ Contract: a failed warm driver run keeps only its report folder and an ended owner record; it runs isolated because a failed original run closes the admission of its process.
 * @see ../../🧬️schema/🔣️.json */
import {registerIsolatedBuildTestV1} from "../../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {expect} from "bun:test";
import {mkdtempSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {NATIVE_BUILD_DRIVER_POLICY_V1} from "../../../🟦️.ts";
import {artifacts,stubCargo,stubWorkspace,runStub} from "../../../🧪️tests/🎭️stub/🟦️.ts";
import {readRunOwnerV1,runOwnerStateV1} from "../../🟦️.ts";

registerIsolatedBuildTestV1(import.meta.path,"a failed warm run keeps only its report and an ended owner record",{bodyMilliseconds:120_000,scope:{kind:"body"}},async checkpoint=>{
 const root=mkdtempSync(join(artifacts,"o-")),cargo=stubCargo(root),pass=stubWorkspace(root,"hub",["comp-a"],"release"),entries:string[][]=[],states:string[]=[];
 await expect(runStub(root,{version:1,passes:[pass]},cargo,{},"stderr-exit",({held})=>{
  const runs=join(held.root,"cache",NATIVE_BUILD_DRIVER_POLICY_V1.warmRoot);
  for(const name of readdirSync(runs)){entries.push(readdirSync(join(runs,name)).sort());states.push(runOwnerStateV1(readRunOwnerV1(join(runs,name))));}
 })).rejects.toThrow(/cargo exit 101/u);
 expect(entries).toEqual([["owner.json","r"]]);
 expect(states).toEqual(["settled"]);
 checkpoint();
},/cargo exit 101/u);
