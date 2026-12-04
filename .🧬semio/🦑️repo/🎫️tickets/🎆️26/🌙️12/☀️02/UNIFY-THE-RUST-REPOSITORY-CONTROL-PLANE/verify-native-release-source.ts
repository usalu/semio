/** ⏱️ Compares both real release prepublication verification readers on one retained source cut. */
import assert from "node:assert/strict";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {withReleaseInstallationInvocation} from "./with-release-installation.ts";

const [checkout,snapshot,...modes]=process.argv.slice(2);
assert(checkout&&snapshot&&modes.length>0&&modes.every(mode=>mode==="typescript"||mode==="rust"||mode==="serial-rust"));
const origin=resolve(checkout),root=resolve(snapshot),state=dirname(dirname(root));
const load=(path:string)=>import(pathToFileURL(join(origin,path)).href);
const framework="🧰️framework/🔨️modules/",repository="🧰️framework/🛍️products/🦑️repo/🔨️modules/";
const {requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1}=await load(framework+"🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const routing=await load(framework+"🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const release=await load(repository+"💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts");
const {SOURCE_DIGEST_WORKER_V1,createNativeSourceDigestReaderV1}=await load(repository+"📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts");
const {canonicalMcpBinV1}=await load(repository+"📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts");
const source=canonicalMcpBinV1(origin,"release"),destination=dirname(source);
const {digest,files}=await requireCheckoutSnapshotRootV1(root,origin);
const cut={root,origin,state,digest},prior=release.priorRepoReleaseForSourceVerificationV1();
assert(prior&&prior.executable!==source,"Verified prior installation required");
await withReleaseInstallationInvocation(origin,async invocation=>{
 for(const mode of modes){
  const control=routing.createIssuedResourceControlV1(invocation,"check:release-cut",0),start=performance.now();
  let observed=0;
  if(mode==="serial-rust"){
   const current=release.priorRepoReleaseForSourceVerificationV1();
   assert(current&&current.executable===prior.executable&&current.digest===prior.digest&&current.releaseDigest===prior.releaseDigest);
   const read=createNativeSourceDigestReaderV1(current.executable,invocation,control);
   let published=-Infinity;
   const verified=await verifyCheckoutSnapshotV1(root,{signal:control.signal,strictLinks:true,fileObserver:{
    maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,
    pendingBatches:1,
    read:async(paths:readonly string[],signal:AbortSignal)=>{
     const digests=await read(root,paths,signal);
     if(digests)observed+=digests.filter((digest:string|null)=>digest!==null).length;
     return digests;
    },
   },onProgress:async(files:number)=>{
    if(files!==1&&files%256!==0)return;
    const now=performance.now();
    if(now-published>=1000){await control.publish({resource:"repo:release-source",mode:"shared",elapsedMs:now-start});published=now;}
    await control.yieldContinuation();
   }});
   assert(verified.ok&&verified.digest===digest&&!verified.extra.length);
  }else observed=await release.verifyFrozenRepoReleaseSourceV1(cut,source,destination,control,mode==="rust"?{invocation,prior}:undefined);
  assert(mode!=="typescript"?observed>0:observed===0,"Expected selected release source verification reader");
  console.log(JSON.stringify({mode,milliseconds:performance.now()-start,files,rustObserved:observed,digest,worker:mode!=="typescript"?prior.digest:undefined}));
 }
});
