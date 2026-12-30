import {AsyncLocalStorage} from "node:async_hooks";
import {resolve} from "node:path";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🟦️.ts";
import {withManagedCheckoutCargoRegistrySourceV1} from "../../../../🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts";
import catalog from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json" with {type:"json"};
import {managedBrowserToolsSelectionV1} from "../📸️selection/🟦️.ts";

type Scope={invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;root:string;digest:string;owner:string;live:boolean};
const scopes=new AsyncLocalStorage<Scope>();

/** 🔏️ Holds the exact managed checkout and registry source for one selected engine owner. */
export async function withManagedBrowserEngineV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,id:string,body:()=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),args=(authority.original as {arguments?:readonly string[]}).arguments,selected=args&&managedBrowserToolsSelectionV1(args);
 if(!selected||!selected.engines.includes(id)||authority.original.buildMode!=="release"||[authority.repositoryRoot,authority.originalRoot,authority.sourceRoot,authority.codeRoot].some(value=>resolve(value)!==resolve(workspace)))throw Error("Exact live release browser engine Original required");
 readOwnedBuildInvocationV1(workspace,invocation,args!.slice(1));
 const row=catalog.packages.find(value=>value.id===id);if(!row)throw Error("Selected browser engine owner required");
 return withManagedCheckoutCargoRegistrySourceV1(workspace,selected.sourceDigest,invocation,control,async held=>{
  if(resolve(held.origin)!==resolve(workspace)||held.digest!==selected.sourceDigest)throw Error("Exact managed browser engine checkout required");
  const scope:Scope={invocation,control,workspace:resolve(workspace),root:resolve(held.root),digest:held.digest,owner:resolve(workspace,row.sourceOwner),live:true};
  try{return await scopes.run(scope,body);}finally{scope.live=false;}
 });
}

/** 🛂️ Reads only the live scoped authority for the selected original engine owner. */
export function managedBrowserEngineSourceV1(invocation:ScriptInvocation,control:ResourceLeaseControl,workspace:string,owner:string):Readonly<{root:string;origin:string;digest:string}>|undefined{
 const scope=scopes.getStore();if(!scope)return;
 if(!scope.live||scope.invocation!==invocation||scope.workspace!==resolve(workspace)||scope.owner!==resolve(owner))throw Error("Exact managed browser engine authority required");
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);
 return Object.freeze({root:scope.root,origin:scope.workspace,digest:scope.digest});
}
