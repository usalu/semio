import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [candidate]=process.argv.slice(2);
const root=process.cwd();
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file";
const {runTestFileCliV1}=await import(pathToFileURL(join(root,path,"⌨️command/🟦️.ts")).href);
const fixture=await Bun.file(join(root,path,"🏃️run/🐹️go/🧪️tests/outer-plan.json")).json();
const named=await Bun.file(new URL("./go-test-file-outer-route-inputs.json",import.meta.url)).json();
for(const row of fixture.cancellation){
 const controller=new AbortController(),output=[],notices=[];
 let local=0;
 if(row.when==="before")controller.abort(Error("pre-admission cancellation"));
 else queueMicrotask(()=>controller.abort(Error("pending pre-admission cancellation")));
 const environment={...process.env,SEMIO_TEST_FILE_GO_PLANNER:candidate,SEMIO_TEST_FILE_OFFLOAD:"never"};
 const status=await runTestFileCliV1(root,[`--lang=${row.language}`,"--json","--",named.file],environment,text=>output.push(text),{
  directory:root,notice:text=>notices.push(text),run:{capacitySignal:controller.signal,ensureWarden:()=>{local++;},capacity:async()=>{local++;throw Error("unexpected local admission");}},
 });
 assert.equal(status,row.exit);
 assert.deepEqual(output,[]);
 assert.deepEqual(notices,[]);
 assert.equal(local,0);
}
console.log(JSON.stringify({scopedCancellation:fixture.cancellation.length,localFallbackStarted:false}));
