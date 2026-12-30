import{expect,test}from"bun:test";
import{requireRemoteCacheShapeV1}from"../../🟦️.ts";
import cases from"./🔣️cases.json"with{type:"json"};

test("the shared answers print what the runtime's JSON and the schema validator give",()=>{
 for(const row of cases.answers){
  let printed:string|null=null;
  try{const result={version:1,action:"list",evidence:JSON.parse(row.body).evidence};requireRemoteCacheShapeV1("EvidenceList",result,"Closed remote cache evidence list required");printed=JSON.stringify(result,null,2)+"\n";}catch{}
  expect(printed,row.name).toBe(row.output);
 }
});
