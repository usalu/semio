import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import * as routing from "@semio-tech/process/routing";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";

test("held proof catches changed physical source under a real retained release lane",async()=>{
 const dir=process.env.SEMIO_TEST_ARTIFACT_DIR!;const box=realpathSync(mkdtempSync(join(dir,"held-proof-"))),workspace=join(box,"workspace"),old=process.env.SEMIO_LAND_CACHE;mkdirSync(workspace);writeFileSync(join(workspace,"Cargo.toml"),"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n");process.env.SEMIO_LAND_CACHE=join(box,"cache");
 try{
  const framework=resolve("🧰️framework/🔨️modules/🏃️process"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),modelPath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts"),proofPath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts");
  const {captureCheckoutSnapshotV1}=await import(join(framework,"🏗️build/📸️checkout-snapshot/🟦️.ts")),{cargoProvenanceRowsDigestV1}=await import(join(framework,"📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts")),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts")),{withFrozenReleaseSourceLaneV1,requireFrozenReleaseSourceLaneV1}=await import(join(library,"⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts")),{assertComponentCheckoutProvenanceV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts")),{checkResourceLeaseControl}=await import("@semio-tech/process/leases");
  const original=await Bun.file(join(workspace,"Cargo.toml")).bytes(),rows=[["Cargo.toml",createHash("sha256").update(original).digest("hex")]] as const,sourceTreeDigest=cargoProvenanceRowsDigestV1(rows),snapshot=await captureCheckoutSnapshotV1({workspace,entries:["Cargo.toml"]}),caps=createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site","demo","release"],"nx",{SEMIO_BUILD_MODE:"release"});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:held-proof-real-lane",maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{
   const control=routing.createIssuedResourceControlV1(invocation,"test:held-proof",0);let checks=0;
   const model={control,intent:{mode:"release",pluginId:"fixture"},sources:{rows,sourceTreeDigest},receipt:{sourceTreeDigest},recheck:async()=>{checks++}};
   const ports={requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1:routing.requireIssuedResourceControlDescendantV1,checkResourceLeaseControl,readComponentModelIntentV1:()=>model.intent,readNativeCallerAuthorityV1:()=>({original:{buildMode:"release"}}),requireComponentSourceV1:()=>undefined,sameCallerCheckoutV1:()=>true,withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({root:box,storage:{},control},control),withResolvedComponentModelV1:async(_p:any,_i:any,_s:any,body:any)=>body({},()=>{}),withRepositoryArtifactV1:async(_r:any,body:any)=>body({}),withRepositoryArtifactTaskV1:async(_r:any,_i:any,body:any)=>body({control}),readRetainedComponentModelV1:async()=>model};
   const reader=await loadProductFunctionsV1(modelPath,["withComponentModelV1","recheckHeldComponentModelV1"],ports);
   const proof=await loadProductFunctionsV1(proofPath,["withFrozenLocalSiteHeldModelsV1"],{requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,checkResourceLeaseControl,requireFrozenReleaseSourceLaneV1,recheckHeldComponentModelV1:reader.recheckHeldComponentModelV1,assertComponentCheckoutProvenanceV1});
   const {readNativeCallerAuthorityV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts")),{nativeBrowserSiteSelectionV1}=await import(join(library,"🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts"));
   const selection=await loadProductFunctionsV1(proofPath,["requirePinnedLocalSiteSelectionV1"],{requireIssuedScriptInvocationV1:routing.requireIssuedScriptInvocationV1,requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,checkResourceLeaseControl,requireFrozenReleaseSourceLaneV1,readNativeCallerAuthorityV1,nativeBrowserSiteSelectionV1});
   await withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control,async lane=>reader.withComponentModelV1(workspace,invocation,{},control,async(held:any)=>{
    expect(()=>selection.requirePinnedLocalSiteSelectionV1(invocation)).toThrow();expect(()=>selection.requirePinnedLocalSiteSelectionV1(invocation,{lane,control})).not.toThrow();expect(()=>selection.requirePinnedLocalSiteSelectionV1(invocation,{lane:{},control})).toThrow();
    await proof.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[held],async(recheck:any)=>{await recheck()});expect(checks).toBe(6);
    await expect(proof.withFrozenLocalSiteHeldModelsV1(invocation,control,lane,[held],async()=>{writeFileSync(join(snapshot.root,"Cargo.toml"),"changed");})).rejects.toThrow();
   }));
  });
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(box,{recursive:true,force:true});}
},30000);
