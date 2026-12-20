#!/usr/bin/env repo
import assert from "node:assert/strict";
import {confirmRepairedInputs} from "./norm-cargo-source-checkpoints.ts";
import {createHash,randomBytes} from "node:crypto";
import {mkdtemp,open,readFile,rm} from "node:fs/promises";
import {basename,join} from "node:path";
import {BundleScript,receiveScriptProcessInvocation,runScriptMain,ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {buildAdmittedCargoArtifactsV1,withAdmittedCompilerStoreV1,withAdmittedPublishedCargoExecutableV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {withCapturedCargoArtifactsTaskV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {withCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {withFrozenReleaseSourceLaneV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import {scopedSnapshotLockRootsV1,settleSnapshotCargoLocksV1,stagedCargoLockEnsurerV1,type CheckoutSettlerV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withCompilerWorkspaceSharedWriteV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

const descriptor="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml";
const component="🌎️hub/🧩️compositions/📕️norm/🧩️component/📦️packages/🦀️rust/Cargo.toml";

/** 📸️ Holds one settled source while producing and observing its Base WASI artifact. */
class HeldBaseNormWasiArtifact extends BundleScript{
 async run(segments:string[]):Promise<void>{
  const preflight=segments.length===1&&segments[0]==="--preflight";
  const describe=segments.length===1&&segments[0]==="--describe";
  assert.ok(preflight||describe||segments.length===0);const workspace=this.repoRoot,invocation=this.invocation,control=scriptCompilerAdmissionControlV1(invocation,"norm:held-base-wasi",0);
  await withAdmittedCompilerStoreV1(workspace,"prototype",control,process.env,async(store)=>{
   const home=store.environment.CARGO_HOME;
   if(!home)throw Error("Actual bounded Cargo registry home required");
   requireNativeStoragePathV1(store.storage.backing.root,home);
   if(preflight)console.log(JSON.stringify({compilerBackingRoot:store.storage.backing.root,registryHome:home,admitted:true}));
  });
  if(preflight)return;
  await confirmRepairedInputs(workspace);
  const settle:CheckoutSettlerV1=input=>withAdmittedCompilerStoreV1(workspace,"prototype",control,process.env,async(store,actual)=>{
   input.signal.throwIfAborted();await confirmRepairedInputs(input.stage);const home=store.environment.CARGO_HOME;if(!home)throw Error("Actual bounded Cargo registry home required");requireNativeStoragePathV1(store.storage.backing.root,home);
   const leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory,scope={manifests:[component],workspaceManifest:(stage:string,manifest:string)=>cargoWorkspaceForManifest(stage,manifest).manifest};
   const roots=await scopedSnapshotLockRootsV1({...input,manifests:scope.manifests,workspaceManifest:scope.workspaceManifest});
   if(roots.length!==1||roots[0]!=="🌎️hub")throw Error("Exact staged Hub workspace required");
   const registry=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"cargo:registry:"+home,mode:"shared",sharedCohort:true,owner:randomBytes(8).toString("base64url"),signal:actual.signal,control:actual});
   try{return await withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,actual,async writer=>{
    const ensure=stagedCargoLockEnsurerV1(async(args,cwd,signal)=>{signal.throwIfAborted();const result=await captureOwnedCommandResultV1("cargo",args,cwd,{control:writer,env:{...store.environment,CARGO_NET_OFFLINE:"true"},output:{maximumBytes:16777216,maximumLines:65536}});signal.throwIfAborted();return result;});
    return settleSnapshotCargoLocksV1({...input,scope,ensure,strict:true,memo:false});
   },"offline-workspace-lock");}finally{registry.release();}
  });
  await withCheckoutSnapshotV1({workspace,omitGeneratedOutputLinks:true,churn:"tolerant",settle,signal:control.signal,onProgress:event=>process.stderr.write(event.text+"\n")},async snapshot=>{
   console.log(JSON.stringify({sourceRoot:snapshot.root,sourceDigest:snapshot.digest,files:snapshot.files,bytes:snapshot.bytes,reused:snapshot.reused}));
   await withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control,releaseSourceCut=>buildAdmittedCargoArtifactsV1(join(snapshot.root,component),["-p","semio-hub-norm-component","--lib","--target","wasm32-wasip2","--jobs","1"],workspace,{invocation,control,producer:"artifact",sourceRoot:snapshot.root,releaseSourceCut,deliverables:[".wasm"],consume:token=>withCapturedCargoArtifactsTaskV1(token,async view=>{
    const matching=[...view.files.values()].filter(path=>basename(path)==="semio_hub_norm_component.wasm");assert.equal(matching.length,1);
    const path=matching[0]!,file=await open(path,"r"),hash=createHash("sha256"),header=Buffer.alloc(8);
    try{const size=(await file.stat()).size;assert.ok(size>8);assert.equal((await file.read(header,0,8,0)).bytesRead,8);assert.deepEqual([...header.slice(0,4)],[0,97,115,109]);for await(const chunk of file.createReadStream({start:0,autoClose:false})){view.control.signal.throwIfAborted();hash.update(chunk);}console.log(JSON.stringify({profile:"prototype",package:"semio-hub-norm-component",target:"wasm32-wasip2",sourceDigest:snapshot.digest,bytes:size,sha256:hash.digest("hex"),observationSha256:view.observationSha256,path}));}finally{await file.close();}
    if(describe)await withAdmittedPublishedCargoExecutableV1(join(workspace,descriptor),"semio-plugin-describe",workspace,"release",invocation,view.control,async (emitter,actual)=>{
     await view.recheck();
     const scratch=await mkdtemp(join(import.meta.dirname,"🗑️generated","base-describe-"));
     try{
      const observed=await captureOwnedCommandResultV1(emitter.path,["describe",path,"--out",scratch],workspace,{control:actual,env:emitter.environment,output:{maximumBytes:262144,maximumLines:4096}});
      assert.equal(observed.status,0,observed.stderr);
      const pack=await readFile(join(scratch,"🛂️.descriptor.semio")),mirror=JSON.parse(await readFile(join(scratch,"🔣️.json"),"utf8"));
      assert.ok(pack.length>0&&mirror&&typeof mirror==="object");
      const descriptorSha256=createHash("sha256").update(pack).digest("hex");
      assert.ok(observed.stdout.includes("semantic_descriptor_sha256="+descriptorSha256));
      await view.recheck();
      console.log(JSON.stringify({profile:"prototype",sourceDigest:snapshot.digest,stage:"guest-describe",descriptorSha256,observationSha256:view.observationSha256}));
     }finally{await rm(scratch,{force:true,recursive:true});}
    });
   })}));
  });
 }
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("build",HeldBaseNormWasiArtifact),{invocation}));
