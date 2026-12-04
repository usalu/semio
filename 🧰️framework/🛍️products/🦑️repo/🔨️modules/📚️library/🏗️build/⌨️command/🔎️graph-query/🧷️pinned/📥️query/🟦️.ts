import type {ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../../⏱️profile/🟨️.mjs";
import {markBuildCapacityPhaseV1} from "../../../../🌡️host-capacity/🚏️marks/🪜️phase/🟦️.ts";
import {requireSelectedGraphQueryOwnersV1} from "../../🎯️owners/🟦️.ts";
import {renderAdmittedBuildGraphQueryV1} from "../../🎨️result/🟦️.ts";

/** 📌️ Answers a read-only query under the original Graph Store and exact immutable publication reader. */
export async function runPinnedBuildGraphQueryV1(root:string,args:readonly string[],invocation:ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<void>{
 await markBuildCapacityPhaseV1("plan");
 const {buildInvocationGraphSelectionV1,requireBuildGraphAdmissionV1}=await profilePhaseV1("graph.query.selection",()=>import("../../../../🕸️graph/🚪️admission/🟦️.ts"));
 const selection=buildInvocationGraphSelectionV1(args);
 await requireSelectedGraphQueryOwnersV1(root,args,selection);
 const {withRepositoryBuildGraphPublicationV1}=await import("../../../../🕸️graph/📌️retained/🟦️.ts");
 const {withRepositoryCacheStoreV1}=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
 await withRepositoryCacheStoreV1(root,"graph",invocation,phaseControl,(_store,actual)=>
   withRepositoryBuildGraphPublicationV1(root,actual,async(graph,_digest,reader)=>{
     requireBuildGraphAdmissionV1(graph,selection);
     reader.signal.throwIfAborted();
     profileMarkV1("graph.query.authority","pinned");
     await renderAdmittedBuildGraphQueryV1(root,args,graph,invocation,reader);
   }));
}
