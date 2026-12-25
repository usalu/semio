/** 🔌️ Contract: a recorded retirement plan stays resumable after its image is attached again under another device number. */
import{expect,test}from"bun:test";
import{rebaseBuildGraphRetirementDeviceV1}from"../../🪟️policy/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

for(const row of fixture.cases)test(row.name,()=>{
 const before=JSON.stringify(row.plan);
 expect(rebaseBuildGraphRetirementDeviceV1(row.plan,row.device)).toEqual(row.expected);
 expect(JSON.stringify(row.plan)).toBe(before);
});
