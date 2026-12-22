import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "./cases.json";
import {openOffloadSessionV1} from "../../🟦️.ts";
import {writeOffloadMemoV1} from "../../🚦️admission/🟦️.ts";

test("a nonlinked transient refusal does not suppress a linked unit",async()=>{
 for(const row of cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-placement-"));
  try{
   writeOffloadMemoV1(root,"declined",{atMs:Date.now(),reason:row.reason,detail:"queue"});
   const result=await openOffloadSessionV1({root,workspace:root,environment:{},linked:row.linked,ports:{endpoint:"http://127.0.0.1:1",instance:"test",token:"test",content:{} as never}});
   expect("decline" in result).toBe(row.declined);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a linked unit still honors a same-store health refusal",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"offload-health-"));
 try{
  const endpoint="http://127.0.0.1:1";
  writeOffloadMemoV1(root,"declined",{atMs:Date.now(),reason:"infrastructure",health:{kind:"http",status:503},cache:createHash("sha256").update(endpoint).digest("hex")});
  const result=await openOffloadSessionV1({root,workspace:root,environment:{SEMIO_REMOTE_EXECUTION_ENDPOINT:endpoint,SEMIO_REMOTE_CACHE_ENDPOINT:endpoint,SEMIO_REMOTE_CACHE_INSTANCE:"main"},linked:true});
  expect(result).toMatchObject({decline:"infrastructure",health:{kind:"http",status:503}});
 }finally{rmSync(root,{recursive:true,force:true});}
});
