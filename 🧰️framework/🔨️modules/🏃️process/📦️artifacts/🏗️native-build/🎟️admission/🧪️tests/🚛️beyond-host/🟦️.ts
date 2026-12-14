/** 🚛️ Contract: a unit known to need more than the final budget of the worker class is beyond every machine of that class, so it queues for a bigger one instead of compiling there.
 * @see ../../🏔️ceiling/🟦️.ts */
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_POLICY_V1,unitBeyondHostKindV1,unitBeyondHostV1} from "../../🟦️.ts";
import vectors from "./🔣️.json";

const policy=ADMISSION_POLICY_V1.unitCeiling;

test("the vectors follow the policy numbers and every case answers as written",()=>{
 expect(vectors.workerClass).toBe(policy.workerClass);
 expect(vectors.classHostMegabytes).toBe(policy.classes["16g"].hostMegabytes);
 expect(vectors.finalMegabytes).toBe(policy.classes["16g"].finalMegabytes);
 for(const row of vectors.cases)expect(unitBeyondHostV1(policy,{crate:row.crate,target:row.target,lto:(row as {lto?:string}).lto},row.learned??undefined,row.host,(row as {holdable?:number}).holdable),row.name).toBe(row.beyond);
 expect(()=>unitBeyondHostV1({...policy,workerClass:"nope"},{crate:"a",target:"b"},undefined,1)).toThrow("unknown-worker-class");
});

test("every case equals the independent Python oracle",()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("../../🏔️ceiling/🧬️schema/🔣️.json",import.meta.url)),fileURLToPath(new URL("../../📒️learned-peaks/🧬️schema/🔣️.json",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const model=JSON.parse(result.stdout) as (string|null)[];
 expect(model).toEqual(vectors.cases.map(row=>row.kind));
 expect((vectors.cases.map(row=>unitBeyondHostKindV1(policy,{crate:row.crate,target:row.target,lto:(row as {lto?:string}).lto},row.learned??undefined,row.host,(row as {holdable?:number}).holdable)??null)) as unknown).toEqual(model);
 expect(vectors.cases.map(row=>unitBeyondHostV1(policy,{crate:row.crate,target:row.target,lto:(row as {lto?:string}).lto},row.learned??undefined,row.host,(row as {holdable?:number}).holdable))).toEqual(vectors.cases.map(row=>row.beyond));
});
