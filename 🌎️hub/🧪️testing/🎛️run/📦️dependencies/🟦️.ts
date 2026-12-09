import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import {withJavascriptDependencyReadStorageV1,withJavascriptDependencyStorageV1,prepareJavascriptDependencies,type RepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {hubCadDependencyOwnerV1} from "../📏️budget/🟦️.ts";

/** 📦️ Prepares and retains the actual Hub workspace dependency generation. */
export async function withHubCadDependenciesV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,body:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,owner=hubCadDependencyOwnerV1(true);
 await withJavascriptDependencyStorageV1(workspace,invocation,control,(store,actual)=>prepareJavascriptDependencies("sync",workspace,store,actual,{kind:"scopes",owners:[owner]}));
 return withJavascriptDependencyReadStorageV1(workspace,invocation,control,owner,body);
}
/** 🧭️ Leaves ordinary test dependency custody unchanged. */
export function withHubSelectedDependenciesV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,cadRoot:boolean,body:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{return cadRoot?withHubCadDependenciesV1(invocation,control,body):withJavascriptDependencyReadStorageV1(readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot,invocation,control,hubCadDependencyOwnerV1(false),body);}

/** 🔎️ Imports the actual shared scenario under Hub dependency custody without running it. */
export function preflightHubCadImportV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{return withHubCadDependenciesV1(invocation,control,async store=>{await store.recheck();const scenario=await import("../../../🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts");if(typeof scenario.runAuthenticatedCadRootV1!=="function")throw Error("Actual CAD scenario module required");await store.recheck();});}
