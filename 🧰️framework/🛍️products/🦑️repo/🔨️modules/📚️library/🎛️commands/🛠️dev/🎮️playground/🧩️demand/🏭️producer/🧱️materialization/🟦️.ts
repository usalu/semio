import {join,dirname} from "node:path";
import {mkdirSync,rmSync} from "node:fs";
import {withRepositoryCompilerStoreV1,withCompilerWorkspaceSharedWriteV1,withCompilerWorkspaceStageWriteV1} from "../../../../../../📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {nativeBuildGenerationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import {stageCacheV1,stageEntryCustodyV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts";
import {requireRetainedBrowserSourceV1,type RetainedBrowserSourceV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts";
import {requireRetainedBrowserModelV1,type RetainedBrowserModelV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts";
import {requireRetainedBrowserAdmissionV1} from "../💽️admission/🟦️.ts";
import {componentStageTargetV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import {transpileComponentModulesV1,optimizeComponentCoresV1,publishComponentBrowserV1,type ComponentModuleWorkV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import {publishRetainedBrowserCompletionV1} from "../../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🟦️.ts";
import type {StageMemoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🏗️ Materializes one verified retained component with real compiler-store custody and no Cargo. */
export async function materializeRetainedBrowserDemandV1(id:string,invocation:ScriptInvocation,control:ResourceLeaseControl,source:RetainedBrowserSourceV1,model:RetainedBrowserModelV1,memory:StageMemoryV1,environment:Readonly<Record<string,string>>):Promise<void>{
 requireRetainedBrowserAdmissionV1(memory,invocation,source,model,control);
 const cut=requireRetainedBrowserSourceV1(source,invocation,control),held=requireRetainedBrowserModelV1(model,invocation,control),target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,held.model.intent.cratePath,"Cargo.toml"));
 if(id!==target.pluginId||id!==held.model.intent.pluginId||!target.directoryName||!environment.SEMIO_HOST_CAPACITY_GRANT)throw Error("Exact admitted retained browser producer required");
 await withRepositoryCompilerStoreV1(cut.workspace,"prototype",control,environment,async(store,phase)=>{
  const leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory;
  await withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,phase,async writer=>{
   requireRetainedBrowserAdmissionV1(memory,invocation,source,model,writer);
   const targetDirectory=store.environment.CARGO_TARGET_DIR;if(!targetDirectory)throw Error("Compiler target workspace required");
   const generation=nativeBuildGenerationV1("warm",join(store.root,"components"),{target:targetDirectory,build:store.buildDirectory});
   try{
    const directory=join(generation.root,"w",target.packageName);requireNativeStoragePathV1(store.storage.backing.root,directory);mkdirSync(directory,{recursive:true});
    const work:ComponentModuleWorkV1={invocation,repoRoot:cut.workspace,target,retainedBrowserSource:source,retainedBrowserModel:model,deliverable:{profile:"prototype",directory:dirname(held.model.component),wasm:held.model.component,receipt:held.model.receiptPath},cache:stageCacheV1(generation.stages,stageEntryCustodyV1(leaseDirectory,writer)),work:directory,environment:store.environment,control:writer,memory};
    const transpiled=await transpileComponentModulesV1(work),optimized=await optimizeComponentCoresV1(work,transpiled,1);
    await publishComponentBrowserV1(work,transpiled,optimized,held.model.receipt,held.sources,(phase,body)=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,phase,stage=>{requireNativeStoragePathV1(store.storage.backing.root,work.work);requireNativeStoragePathV1(store.storage.backing.root,transpiled.directory);if(optimized)requireNativeStoragePathV1(store.storage.backing.root,optimized.directory);return body(stage);}));
    await withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,writer,stage=>publishRetainedBrowserCompletionV1({...work,control:stage},model));
   }finally{rmSync(generation.root,{recursive:true,force:true});}
  });
 },undefined,true);
}

