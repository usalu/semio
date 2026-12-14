import{existsSync}from"node:fs";
import{randomBytes}from"node:crypto";
import{acquireQueuedResourceLease,type ResourceLeaseControl}from"../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,withContainedIssuedResourceControlV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ScriptInvocation}from"../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🟦️.ts";
import{persistentStateHandoffLayoutV1,persistentStatePolicyV1}from"../../../../../../../../../../🔨️modules/🏃️process/💾️state/📋️layout/🟦️.ts";
import{prepareNativePersistentStateTransferDestinationV1}from"../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/🚚️transfer/🟦️.ts";
import{withNativePersistentStateTransferCompletionV1}from"../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📤️publication/🧾️settlement/🟦️.ts";
import{releaseNativePersistentStateSourceV1,withNativePersistentStateReleaseProofV1}from"../../../../../../../../../../🔨️modules/🏃️process/💾️state/🤝️handoff/📥️source/🟦️.ts";
import type{NativeImageStorageV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../🟦️.ts";
import{repositoryCachePartitionNativeImageV1,repositoryLeaseDirectoryV1,requoteReleasedRepositoryProductsChargeV1,withExistingRepositoryStrictCommandLeasesV1,withRepositoryCommandCustodyV1}from"../🟦️.ts";
import{stateChargePolicyV1}from"../📐️layout/🟦️.ts";
import{openRepositoryCachePartitionV1}from"../♻️reset/🟦️.ts";
import{inspectRepositoryProductsTransferChargeV1,withExistingRepositoryProductsReadV1}from"../🏪️store/🟦️.ts";

async function withPartition<T>(image:NativeImageStorageV1,body:()=>Promise<T>):Promise<T>{
 let failed=false,failure:unknown;
 try{return await body();}
 catch(error){failed=true;failure=error;throw error;}
 finally{try{await image.close();}catch(error){if(failed&&!Object.is(failure,error))throw new AggregateError([failure,error],"Development State handoff and partition close failed");throw error;}}
}

const stateBytes=persistentStatePolicyV1().chargeBytes;

/** 🧬️ Restores ordinary development admission only for the exact existing Products gap owned by displaced State. */
export async function settleRepositoryDevelopmentStateTransferV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,progress?:(bytes:number,totalBytes:number)=>void):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 if(process.platform!=="darwin")return false;
 const readCharge=(actual:ResourceLeaseControl)=>withExistingRepositoryStrictCommandLeasesV1(workspace,invocation,actual,()=>inspectRepositoryProductsTransferChargeV1(workspace,invocation,actual,stateBytes));
 const admitted=(value:Awaited<ReturnType<typeof readCharge>>)=>value?.disposition==="below-policy"&&value.expectedBytes-value.receiptBytes===stateBytes&&(value.stateBytes===stateBytes||value.stateBytes===0);
 const probe=await withContainedIssuedResourceControlV1(control,readCharge);
 if(probe.status!=="completed"||!admitted(probe.value))return false;
 const budget=repositoryCacheBudgetV1(workspace);
 if(probe.value?.stateBytes===0&&!existsSync(budget.partitions.state.directory))return false;
 const leases=await openRepositoryCachePartitionV1(workspace,"leases",control,"existing");
 return withPartition(leases,()=>withRepositoryCommandCustodyV1(workspace,leases,async()=>{
  const leaseDirectory=repositoryLeaseDirectoryV1(workspace),resource="development-state:products-transfer:"+workspace;
  const gate=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control});
  try{
   const current=await readCharge(control);
   if(!admitted(current))return false;
   const state=await openRepositoryCachePartitionV1(workspace,"state",control,current?.stateBytes===0?"existing":"create");
   return await withPartition(state,async()=>{
    const parent=repositoryCachePartitionNativeImageV1(state),parentPolicy=stateChargePolicyV1(workspace,parent.root);
    if(current?.stateBytes===0&&!existsSync(persistentStateHandoffLayoutV1(parent.root).completed))throw Error("Completed development State required after Products release");
    await prepareNativePersistentStateTransferDestinationV1({parent,parentPolicy,invocation,control,progress,withSource:body=>withExistingRepositoryStrictCommandLeasesV1(workspace,invocation,control,()=>withExistingRepositoryProductsReadV1(workspace,invocation,control,body))});
    return withNativePersistentStateTransferCompletionV1({parent,parentPolicy,invocation,control},async(completion,actual)=>{
     const products=await openRepositoryCachePartitionV1(workspace,"products",actual,"existing");
     return withPartition(products,async()=>{
      const source=repositoryCachePartitionNativeImageV1(products),layout=budget.partitions.products;
      const request={parent:source,parentPolicy:{version:1 as const,root:source.root,leaseDirectory,capacityBytes:layout.capacityBytes,maximumWorkspaceBytes:layout.filesystemBytes,maximumArtifactBytes:layout.maximumArtifactBytes},completion,invocation,control:actual};
      await releaseNativePersistentStateSourceV1(request);
      return withNativePersistentStateReleaseProofV1(request,(proof,released)=>requoteReleasedRepositoryProductsChargeV1(workspace,products,invocation,released,proof));
     });
    });
   });
  }finally{gate.release();}
 }));
}
