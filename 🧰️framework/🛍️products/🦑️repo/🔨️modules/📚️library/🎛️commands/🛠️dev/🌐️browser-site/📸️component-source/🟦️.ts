import {join} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,withExistingCheckoutSnapshotV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {nativeBrowserSiteSelectionV1} from "../🧭️selection/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../../🏗️build/📥️caller/🪪️owned/🟦️.ts";

/** 📸️ Resolves only the managed checkout digest named by the actual live site Original. */
export async function inspectNativeComponentSourceV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,field:"componentSource"|"frontendSource"="componentSource"):Promise<Readonly<{root:string;digest:string}>|undefined>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),args=(authority.original as {arguments?:readonly string[]}).arguments,selected=nativeBrowserSiteSelectionV1(args);
 if(!selected||!args||authority.repositoryRoot!==workspace||authority.originalRoot!==workspace||authority.sourceRoot!==workspace||authority.codeRoot!==workspace||authority.original.buildMode!=="release")throw Error("Exact live native site Original required");readOwnedBuildInvocationV1(workspace,invocation,args.slice(1));
 const digest=selected[field];if(digest===undefined)return;const root=join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(digest));
 return withExistingCheckoutSnapshotV1(workspace,root,control.signal,async snapshot=>{if(snapshot.root!==root||snapshot.origin!==workspace||snapshot.digest!==digest)throw Error("Exact native component source receipt required");return Object.freeze({root,digest})});
}
