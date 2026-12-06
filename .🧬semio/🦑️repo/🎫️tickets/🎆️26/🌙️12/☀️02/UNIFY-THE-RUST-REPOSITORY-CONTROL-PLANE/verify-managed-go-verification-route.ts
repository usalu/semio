/** 🧰️ Exercise the real exact-ID public command body under issued control. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [workspace,worker]=process.argv.slice(2);
const from=(path:string)=>import(pathToFileURL(join(workspace,path)).href);
const tool="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/";
const {runToolsVerifyV1}=await from(tool+"⌨️command/🟦️.ts");
const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const report=[];
const previous=process.env.SEMIO_TOOL_REPORT_EXECUTABLE;
try{
 for(const language of ["en","de"]){
  const outputs=[];
  for(const native of [false,true]){
   process.env.SEMIO_LANGUAGE=language;
   if(native) process.env.SEMIO_TOOL_REPORT_EXECUTABLE=worker;
   else delete process.env.SEMIO_TOOL_REPORT_EXECUTABLE;
   const notice:string[]=[];
   const envelope=createScriptProcessEnvelope({version:1,owner:"fixture:tools:verify-report",maximumElapsedMilliseconds:10000},{},Date.now());
   const result=await withScriptProcessEnvelope(envelope,async(original:Parameters<typeof createIssuedResourceControlV1>[0])=>{
    const control=createIssuedResourceControlV1(original,"tools:verify-report-fixture",0);
    return runToolsVerifyV1(workspace,control,["go"],(line:string)=>notice.push(line));
   });
   assert.equal(result,0,notice.join("\n"));
   assert.match(notice[1]??"",/go\s+1\.\d+\.\d+\s+1\.\d+\.\d+/);
   outputs.push(notice);
  }
  assert.deepEqual(outputs[0],outputs[1]);
  report.push({language,status:0,versionRow:outputs[1][1]});
 }
 console.log(JSON.stringify({reports:report}));
}finally{
 if(previous===undefined)delete process.env.SEMIO_TOOL_REPORT_EXECUTABLE;
 else process.env.SEMIO_TOOL_REPORT_EXECUTABLE=previous;
}
