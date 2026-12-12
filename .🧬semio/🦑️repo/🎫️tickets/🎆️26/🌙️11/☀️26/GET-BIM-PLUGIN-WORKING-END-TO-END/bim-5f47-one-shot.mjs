import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { matchingCompilerReceiptV1 } from "./bim-successor-publication.mjs";
import { publicationModuleV1 } from "./bim-acceptance-runner.mjs";

const root=process.cwd();
const cut="5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32";
const source="/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2";
const ticket=dirname(fileURLToPath(import.meta.url));
const [execute,run,waitOption,waitSeconds,...extra]=process.argv.slice(2);
assert.equal(execute,"--run","Pass --run and the exact managed publication run ID");
assert.equal(extra.length,0);
assert.match(run??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u,"Invalid managed publication run ID");
if(waitOption!==undefined){
  assert.equal(waitOption,"--wait-seconds");
  assert.match(waitSeconds??"",/^[1-9]\d{0,3}$/u,"Expected a positive wait in seconds");
  assert.ok(Number(waitSeconds)<=5400,"Wait must fit the source hold");
}
const runDirectory=resolve(root,".cache/f/runs",run);
const module=await publicationModuleV1(root,{"--publication":"source-cut","--source-cut":cut});
const deadline=Date.now()+Number(waitSeconds??0)*1000;
let receipt;
let lastPending;
for(;;){
  if(waitSeconds!==undefined){
    const publisher=JSON.parse(await readFile(join(runDirectory,"run.json"),"utf8"));
    assert.equal(publisher.id,run);
    assert.equal(publisher.pid,Number(run.split("-")[1]));
    assert.equal(publisher.state,"running","The selected publisher stopped before browser acceptance");
    process.kill(publisher.pid,0);
  }
  receipt=await readFile(join(module,"🧾️receipt.json"),"utf8").then(JSON.parse,error=>{if(error.code==="ENOENT")return null;throw error;});
  let pending="awaiting-publication";
  if(receipt){
    assert.equal(receipt.pluginId,"bim");
    assert.match(receipt.wasmSha256,/^[a-f0-9]{64}$/u);
    let response;
    try{
      response=await fetch("http://127.0.0.1:16309/🔌️plugin-modules/🏬️bim/🧾️receipt.json",{signal:AbortSignal.timeout(2000)});
    }catch{
      pending="awaiting-server";
    }
    if(response){
      assert.equal(response.status,200);
      assert.deepEqual(await response.json(),receipt);
      break;
    }
  }
  if(pending!==lastPending)console.log(pending);
  lastPending=pending;
  const remaining=deadline-Date.now();
  if(remaining<=0)process.exit(3);
  await new Promise(resolve=>setTimeout(resolve,Math.min(12000,remaining)));
}
const provenance=await matchingCompilerReceiptV1(resolve(root,".cache/f/runs",run,"output.log"),resolve(root,".cache/b/r/m/components/runs"),source,receipt.wasmSha256);
const pins=JSON.parse(await readFile(join(ticket,"bim-browser-export-pins.json"),"utf8"));
assert.equal(pins.length,2);
const args=["tools","exec","--light","bun","--",join(ticket,"bim-acceptance-runner.mjs"),"--source-root",source,"--source-cut",cut,"--publication","source-cut","--url","http://127.0.0.1:16309","--provenance",provenance,"--component-sha256",receipt.wasmSha256,...pins.flatMap(([path,sha])=>["--source-sha256",`${sha}=${path}`]),"--ifc-reader","installed","--scenario","house","--house-isolated","gbxml,ifc,glb,svg,bcf,pdf","--scenario","house-viewer","--scenario","office","--scenario","demo-edited","--keep-going"];
console.log(JSON.stringify({state:"starting-one-acceptance",run,cut,provenance,sha256:receipt.wasmSha256,phases:9}));
const child=spawn("repo",args,{cwd:root,stdio:"inherit",env:process.env});
const result=await new Promise((ok,fail)=>{child.once("error",fail);child.once("exit",(code,signal)=>ok({code,signal}));});
if(result.signal)throw Error(`Acceptance interrupted by ${result.signal}`);
process.exitCode=result.code??1;
