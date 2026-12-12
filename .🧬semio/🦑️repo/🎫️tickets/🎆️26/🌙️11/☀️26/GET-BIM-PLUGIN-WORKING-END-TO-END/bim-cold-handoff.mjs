import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {readFile} from "node:fs/promises";
import {join,resolve,dirname} from "node:path";
import {createInterface} from "node:readline";
import {fileURLToPath,pathToFileURL} from "node:url";
import {provenanceInputsV1,verifySourceDigestsV1,verifyBimCompilerArtifactV1,publicationModuleV1,withAcceptanceSourceCutV1} from "./bim-acceptance-runner.mjs";

export const CUT="5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32";
export function coldReadyV1(line){
 const prefix="[script] ",payload=line.startsWith(prefix)?line.slice(prefix.length):line;let row;try{row=JSON.parse(payload);}catch{return undefined;}
 if(row.kind!=="retained-browser-cold-ready")return undefined;
 assert.deepEqual(Object.keys(row).sort(),["kind","owner","pid","port","sourceDigest","version"].sort());
 assert.equal(row.version,1);assert.equal(row.sourceDigest,CUT);assert.match(row.owner,/^s:[a-f0-9]{64}$/u);assert.ok(Number.isSafeInteger(row.pid)&&row.pid>0);assert.ok(Number.isInteger(row.port)&&row.port>0&&row.port<=65535);return row;
}
export function requireColdLeaseV1(ready,lease){
 assert.ok(lease);assert.equal(lease.version,1);assert.equal(lease.owner,ready.owner);assert.equal(lease.pid,ready.pid);assert.equal(lease.port,ready.port);assert.equal(lease.variant,"bim");assert.equal(lease.profile,"prototype");assert.equal(lease.state,"serving");assert.equal(lease.origin,`http://127.0.0.1:${ready.port}`);
}
export async function verifyColdHandoffSourceV1({workspace,source,digest,receipt,wasmSha,pins},signal,hold) {
 return withAcceptanceSourceCutV1(workspace,source,digest,signal,hold,async()=>{
  verifyBimCompilerArtifactV1(receipt,wasmSha);
  await verifySourceDigestsV1(source,provenanceInputsV1(receipt,source,[...pins.keys()]),pins);
 });
}
async function main(){
 const [flag,run,...extra]=process.argv.slice(2);assert.equal(flag,"--publisher-run");assert.equal(extra.length,0);assert.match(run??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u);
 const workspace=process.cwd(),ticket=dirname(fileURLToPath(import.meta.url)),source="/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2",runDir=resolve(workspace,".cache/f/runs",run),state=JSON.parse(await readFile(join(runDir,"run.json"),"utf8"));
 assert.equal(state.id,run);assert.equal(state.state,"running");assert.equal(state.pid,Number(run.split("-")[1]));
 const command="repo capacity run --memory=2048 --cpu=1 --jobs=1 -- repo tools exec --light python -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/browser-cold-launch-guard.py --launch";assert.equal(state.command,Buffer.from(command).subarray(0,200).toString());
 const identityApi=await import(pathToFileURL(resolve(workspace,"🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts")).href);assert.ok(identityApi.processPidExistsV1(state.pid));
 const ready=[];for await(const line of createInterface({input:createReadStream(join(runDir,"output.log")),crlfDelay:Infinity})){const row=coldReadyV1(line);if(row)ready.push(row);}assert.equal(ready.length,1,"One publisher readiness record required");const selected=ready[0];assert.ok(identityApi.processPidExistsV1(selected.pid));
 const instanceApi=await import(pathToFileURL(resolve(workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts")).href),layout=instanceApi.serveInstanceLayoutV1(workspace,selected.owner,"bim","prototype",{version:1,sourceDigest:CUT});requireColdLeaseV1(selected,instanceApi.readServeInstanceLeaseV1(layout));
 const module=await publicationModuleV1(workspace,{"--publication":"source-cut","--source-cut":CUT}),receipt=JSON.parse(await readFile(join(module,"🧾️receipt.json"),"utf8"));assert.equal(receipt.pluginId,"bim");assert.equal(receipt.wasmSha256,"97e3a50642a38ee5c3c4f60660eccf80dc07dc22778ba5ea13ce536bcd914ac9");const url=`http://127.0.0.1:${selected.port}`,response=await fetch(url+"/🔌️plugin-modules/🏬️bim/🧾️receipt.json",{signal:AbortSignal.timeout(2000)});assert.equal(response.status,200);assert.deepEqual(await response.json(),receipt);
 const producer=resolve(workspace,".cache/f/runs/20261210T035120288Z-57795-flz44p/output.log"),matcher=/components[\\/]runs[\\/]wbwmwz8(?![A-Za-z0-9_-])/u;let linked=false;for await(const line of createInterface({input:createReadStream(producer),crlfDelay:Infinity}))if(matcher.test(line)){linked=true;break;}assert.ok(linked,"Original producer log must name the exact compiler lane");
 const provenance=join(ticket,"🗑️generated/bim-5f47-original-provenance.json"),bytes=await readFile(provenance);assert.equal(createHash("sha256").update(bytes).digest("hex"),"4591ee5936165d112a0c73ce3940dee00bfaae8d8adbfb7213bdb76b16d8c59f");const native=JSON.parse(bytes),pins=new Map(JSON.parse(await readFile(join(ticket,"bim-browser-export-pins.json"),"utf8")));assert.equal(pins.size,2);const snapshotApi=await import(pathToFileURL(resolve(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
 await verifyColdHandoffSourceV1({workspace,source,digest:CUT,receipt:native,wasmSha:receipt.wasmSha256,pins},AbortSignal.timeout(10000),snapshotApi.withExistingCheckoutSnapshotV1);
 requireColdLeaseV1(selected,instanceApi.readServeInstanceLeaseV1(layout));const after=JSON.parse(await readFile(join(runDir,"run.json"),"utf8"));assert.equal(after.state,"running");assert.equal(after.pid,state.pid);assert.ok(identityApi.processPidExistsV1(state.pid)&&identityApi.processPidExistsV1(selected.pid));
 const args=["tools","exec","--light","bun","--",join(ticket,"bim-acceptance-runner.mjs"),"--source-root",source,"--source-cut",CUT,"--publication","source-cut","--url",url,"--provenance",provenance,"--component-sha256",receipt.wasmSha256,...[...pins].flatMap(([path,sha])=>["--source-sha256",`${sha}=${path}`]),"--ifc-reader","installed","--scenario","house","--house-isolated","gbxml,ifc,glb,svg,bcf,pdf","--scenario","house-viewer","--scenario","office","--scenario","demo-edited","--keep-going"];
 console.log(JSON.stringify({state:"ready-to-launch-acceptance",publisher:run,producer:"20261210T035120288Z-57795-flz44p",sourceDigest:CUT,origin:url,componentSha256:receipt.wasmSha256,command:["repo",...args]}));
}
if(import.meta.main)await main();
