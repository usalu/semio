import {withExistingRepositoryLeaseNamespaceV1,withExistingRepositoryStrictCommandLeasesV1} from "../🟦️.ts";

/** 🔒️ Holds the already issued command lease namespace throughout compiler work. */
export async function withRetainedCompilerLeaseNamespaceV1<T>(workspace:string,invocation:Parameters<typeof withExistingRepositoryStrictCommandLeasesV1>[1],control:Parameters<typeof withExistingRepositoryStrictCommandLeasesV1>[2],body:(directory:string)=>Promise<T>):Promise<T>{
 const run=async(directory:string)=>({value:await body(directory)}),ambient=await withExistingRepositoryLeaseNamespaceV1(workspace,control,run);if(ambient!==undefined)return ambient.value;const strict=await withExistingRepositoryStrictCommandLeasesV1(workspace,invocation,control,()=>withExistingRepositoryLeaseNamespaceV1(workspace,control,run));if(strict===undefined)throw Error("Existing compiler lease namespace required");return strict.value;
}
