import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {CompilerAdmissionControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { readNativeCallerAuthorityV1,sameCallerCheckoutV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { type CargoDependencyNetworkV1 } from "@semio-tech/repo-lib/cargo";
import {buildComponentClosureV1} from "../🧩️driver-stages/🟦️.ts";
import {iteratedComponentSummaryV1,requireIterateComponentOriginalV1} from "../🧩️driver-stages/📸️plan/🧭️closure/🟦️.ts";
/** 🔁️ Builds one iterated component through the same actual managed driver and selected-mode publication. */
export async function iterateComponentV1(workspace:string,invocation:ScriptInvocation,pluginId:string,control:CompilerAdmissionControl,network:CargoDependencyNetworkV1,snapshotSources?:true|string):Promise<void>{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);requireIterateComponentOriginalV1({sameCheckout:sameCallerCheckoutV1(authority.original,workspace),buildMode:authority.original.buildMode});
 const outcome=await buildComponentClosureV1(workspace,new Set([pluginId]),{facet:"browser",invocation,control,network,snapshotSources});console.log(iteratedComponentSummaryV1(pluginId,outcome.report));
}
