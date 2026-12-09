/** 📏️ Contract: a scope never measured books memory by the projects of its closure (base plus a rate per project, never below the floor), and an unknown closure books the flat guess; equal to an independent Python oracle.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{sliceClosureMegabytesV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import{HOST_POLICY_V1}from"../../🟨️.mjs";
import cases from"./🔣️.json";

test("the closure booking equals the Python oracle and a small closure books far less than a whole-closure read",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as number[];
 cases.forEach((item,at)=>expect(sliceClosureMegabytesV1({projects:item.projects??undefined,baseMegabytes:item.base,megabytesPerProject:item.perProject,floorMegabytes:item.floor,fallbackMegabytes:item.fallback})).toBe(expected[at]!));
 expect(expected.slice(0,3)).toEqual([5084,1536,1536]);
});

test("the authored policy carries the rate and the base",()=>{
 const elasticity=HOST_POLICY_V1.sliceHostElasticity as {closureBaseMegabytes:number;megabytesPerProject:number};
 expect(elasticity.megabytesPerProject).toBe(4);expect(elasticity.closureBaseMegabytes).toBe(512);
});
