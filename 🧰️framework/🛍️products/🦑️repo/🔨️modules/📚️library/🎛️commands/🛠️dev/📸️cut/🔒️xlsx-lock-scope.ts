import {relative,sep} from "node:path";
import {componentSnapshotPlanV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import {DESCRIPTOR_EMITTER_MANIFEST_V1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {preparedRendererCargoSelectionsV1,preparedRendererRequestV1} from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {scopedSnapshotLockSettlerV1,settleSnapshotCargoLocksV1,type CheckoutSettlerV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
type FallbackV1=typeof schema.$defs.XlsxLockFallbackReason.enum[number];

/** 🔒️ Limits XLSX lock settlement only when both plans prove the exact registered closure. */
export function xlsxSnapshotLockSettlerV1(workspace:string,selected:ReadonlySet<string>,publishedEmitter=false,integrated=false,report?:(reason:FallbackV1)=>void):CheckoutSettlerV1 {
 const ids=new Set(selected);let reported=false;
 return async input=>{
  const note=(reason:FallbackV1)=>{if(!reported){reported=true;report?.(reason);}},fallback=(reason:FallbackV1)=>{note(reason);return settleSnapshotCargoLocksV1(input);};
  input.signal.throwIfAborted();
  if(ids.size!==(integrated?3:2)||!ids.has("stdio")||!ids.has("stdio-office")||(integrated&&!ids.has("space")))return fallback("selection");
  let manifests:string[];
  try {
   const plans=[componentSnapshotPlanV1(workspace,workspace,ids,"prototype"),componentSnapshotPlanV1(workspace,input.stage,ids,"prototype")];
   if(plans.some(plan=>!plan.passes.length||(plan.jobs?.length??0)>0||Object.values(plan.stageAfter??{}).some(rows=>rows.length>0)))return fallback("plan");
   manifests=[...plans.flatMap(plan=>plan.passes.map(pass=>relative(workspace,pass.manifest).split(sep).join("/"))),...publishedEmitter?[]:[DESCRIPTOR_EMITTER_MANIFEST_V1]];
   if(integrated){
    const request={variant:"s",renderer:"react",profile:"prototype",sourceCut:true,sourceCutComponent:"xlsx"};
    if(!preparedRendererRequestV1(request))return fallback("renderer-request");
    const shape=(plan:typeof plans[number])=>plan.passes.flatMap(pass=>pass.packages.map(row=>JSON.stringify([relative(workspace,pass.manifest).split(sep).join("/"),row.name,relative(workspace,row.manifest).split(sep).join("/")]))).sort();
    if(JSON.stringify(shape(plans[0]!))!==JSON.stringify(shape(plans[1]!)))return fallback("plan-mismatch");
    for(const [index,root] of [workspace,input.stage].entries()){
     const members:string[]=[];
     for(const id of ids){const plan=componentSnapshotPlanV1(workspace,root,new Set([id]),"prototype");if(!plan.passes.some(pass=>pass.packages.length)||(plan.jobs?.length??0)>0||Object.values(plan.stageAfter??{}).some(rows=>rows.length>0))return fallback("component-plan");members.push(...shape(plan));}
     if(new Set(members).size!==members.length||JSON.stringify(members.sort())!==JSON.stringify(shape(plans[index]!)))return fallback("component-mismatch");
    }
    const renderers=[workspace,input.stage].map(root=>preparedRendererCargoSelectionsV1(root,request));
    if(!renderers[0]!.length||JSON.stringify(renderers[0])!==JSON.stringify(renderers[1]))return fallback("renderer-mismatch");
    manifests.push(...renderers[0]!.map(row=>row.manifest));
    for(const manifest of manifests){const live=cargoWorkspaceForManifest(workspace,manifest).manifest,staged=cargoWorkspaceForManifest(input.stage,manifest).manifest;if(!live||live!==staged)return fallback("owner-mismatch");}
   }
  } catch {
   input.signal.throwIfAborted();
   return fallback("plan-error");
  }
  return scopedSnapshotLockSettlerV1({manifests,workspaceManifest:(stage,manifest)=>cargoWorkspaceForManifest(stage,manifest).manifest,onFallback:note})(input);
 };
}
