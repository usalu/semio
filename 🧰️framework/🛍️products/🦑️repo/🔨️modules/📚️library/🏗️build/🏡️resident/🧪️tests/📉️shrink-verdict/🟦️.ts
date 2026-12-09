/** 📉️ Contract: a measured need above what the host can ever give tracked work shrinks the work (one cut level per doubling) instead of waiting for memory that will never be free; equal to the Python oracle.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{sliceShrinkVerdictV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import cases from"./🔣️.json";

test("the shrink verdict equals the Python oracle and the vectors",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as [boolean,number][];
 cases.cases.forEach((item,at)=>{
  const got=sliceShrinkVerdictV1({needMegabytes:item.need,reachableMegabytes:item.reachable??Infinity,headroomBasisPoints:cases.headroomBasisPoints,level:item.level,levels:cases.levels});
  expect([got.shrink,got.level],item.name).toEqual(expected[at]!);
  expect([got.shrink,got.level],item.name).toEqual([item.shrink,item.level_after]);
 });
});
