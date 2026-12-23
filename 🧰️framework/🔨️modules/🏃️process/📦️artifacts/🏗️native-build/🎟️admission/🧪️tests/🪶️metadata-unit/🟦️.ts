/** 🪶️ Contract: a metadata-only unit is forecast from its own history and never from codegen units of its crate. Vectors are shared with the Rust broker and derived by an independent Python oracle.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {admissionSiblingHistoryV1,componentFinalKeyV1,unitKeyV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

const keyOf=(row:typeof fixture.keys[number])=>unitKeyV1({package:fixture.package,crate:fixture.crate,target:row.target,crateTypes:row.crateTypes,emitsLink:row.emitsLink},fixture.profile);

test("the keys of the broker equal the oracle's",()=>{
 const done=Bun.spawnSync([requireTestToolV1("python"),"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(done.exitCode).toBe(0);
 expect(JSON.parse(new TextDecoder().decode(done.stdout))).toEqual(fixture.keys.map(row=>row.key));
 expect(fixture.keys.map(keyOf)).toEqual(fixture.keys.map(row=>row.key));
});

test("a check borrows no codegen peak and a checked component is no component final",()=>{
 const codegen=keyOf(fixture.keys[1]!),history=new Map([[codegen,[{v:1 as const,key:codegen,peakRssBytes:fixture.codegenPeakMegabytes*1048576,peakChargedBytes:0,pressured:false,wallMs:1,cpuMs:1,outputBytes:1,lines:1000,atMs:1,remainingMs:0}]]]);
 expect(admissionSiblingHistoryV1(keyOf(fixture.keys[0]!),1000,history as never,undefined,false)).toEqual([]);
 expect(componentFinalKeyV1(keyOf(fixture.keys[2]!),fixture.profile)).toBe(false);
});
