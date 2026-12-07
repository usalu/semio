/** 🧪 Checks the scheduled Cargo cancellation boundary in both public languages. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const testFile=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file");
const {runTestFileCliV1}=await import(pathToFileURL(join(testFile,"⌨️command/🟦️.ts")).href);
const {testFileTextV1}=await import(pathToFileURL(join(testFile,"📖️texts/🟦️.ts")).href);
const file=join(root,"🧰️framework/🔨️modules/🏃️process/🪓️termination/🦀️.rs");

for(const language of ["en","de"]){
 const outputs:string[]=[],diagnostics:string[]=[];
 let scheduled=0;
 const status=await runTestFileCliV1(root,["--lang="+language,"--json","--",file],
  {...process.env,SEMIO_TEST_FILE_OFFLOAD:"never"},(line:string)=>outputs.push(line),{
   notice:(line:string)=>diagnostics.push(line),
   run:{
    needs:{platform:process.platform,present:async(ids:readonly string[])=>ids,provision:async()=>{},
     system:async()=>true,condition:async()=>true},
    ensureWarden:()=>{},
    cargoFingerprint:()=>"cancelled-oracle",
    schedule:async()=>{scheduled++;return {exit:"cancelled",shared:false};},
    capacity:async()=>{throw Error("cancelled Cargo schedule entered capacity");}
   }
  });
 assert.equal(scheduled,1);
 assert.equal(status,130);
 assert.deepEqual(outputs,[]);
 assert.equal(diagnostics.at(-1),testFileTextV1(language,"run.cancelled"));
 console.log(language+" scheduled Cargo cancellation returned 130 without a verdict");
}
