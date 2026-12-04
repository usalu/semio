import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=dirname(fileURLToPath(import.meta.url)),workspace=resolve(ticket,"../../../../../../..");
const [cut,previous,next]=process.argv.slice(2).map(value=>resolve(value));
assert.ok(cut&&previous&&next);
const receipt=JSON.parse(await readFile(join(cut,".snapshot.json"),"utf8"));
const framework="🧰️framework/🔨️modules/🏃️process";
const worker="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";
const load=(root:string,path:string)=>import(pathToFileURL(join(root,path)).href);
for(const [root,binary,label] of [[cut,previous,"baseline"],[workspace,next,"mode-checked"]] as const){
 const {verifyCheckoutSnapshotV1}=await load(root,framework+"/🏗️build/📸️checkout-snapshot/🟦️.ts");
 const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await load(root,framework+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const {createNativeSourceDigestReaderV1,selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1:policy}=await load(root,worker);
 for(const native of [false,true]){
  const envelope=createScriptProcessEnvelope({version:1,owner:"test:snapshot-mode-measure",maximumElapsedMilliseconds:240000},{},Date.now());
  await withScriptProcessEnvelope(envelope,async (original:unknown)=>{
   const control=createIssuedResourceControlV1(original,"test:snapshot-mode-measure",230000);
   const start=performance.now();
   const read=native?(selectNativeSourceFileReaderV1
    ?await selectNativeSourceFileReaderV1(binary,original,control,cut,control.signal)
    :createNativeSourceDigestReaderV1(binary,original,control)):undefined;
   if(native)assert.ok(read,"Expected an available native worker");
   let observed=0,batches=0;
   const fileObserver=read&&{maximumFiles:policy.maximumFiles,pendingBatches:2,read:async(paths:readonly string[],signal:AbortSignal)=>{
    batches++;
    const files=await read(cut,paths,signal);
    if(files)observed+=files.filter((file:unknown)=>file!==null).length;
    return files;
   }};
   const result=await verifyCheckoutSnapshotV1(cut,{strictLinks:true,signal:control.signal,...fileObserver?{fileObserver}:{}});
   console.log(JSON.stringify({label,native,files:receipt.files,bytes:receipt.bytes,ok:result.ok,changed:result.changed.length,extra:result.extra.length,observed,batches,milliseconds:Math.round(performance.now()-start)}));
   assert.deepEqual(result,{ok:true,digest:receipt.digest,changed:[],extra:[]});
  });
 }
}
