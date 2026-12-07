import {relative,sep} from "node:path";
import {componentSnapshotPlanV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import {DESCRIPTOR_EMITTER_MANIFEST_V1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {scopedSnapshotLockSettlerV1,settleSnapshotCargoLocksV1,type CheckoutSettlerV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";

/** 🔒️ Limits XLSX lock settlement only when both plans prove the exact registered closure. */
export function xlsxSnapshotLockSettlerV1(workspace:string,selected:ReadonlySet<string>,publishedEmitter=false):CheckoutSettlerV1 {
 const ids=new Set(selected);
 return async input=>{
  input.signal.throwIfAborted();
  if(ids.size!==2||!ids.has("stdio")||!ids.has("stdio-office"))return settleSnapshotCargoLocksV1(input);
  let manifests:string[];
  try {
   const plans=[componentSnapshotPlanV1(workspace,workspace,ids,"prototype"),componentSnapshotPlanV1(workspace,input.stage,ids,"prototype")];
   if(plans.some(plan=>!plan.passes.length||(plan.jobs?.length??0)>0||Object.values(plan.stageAfter??{}).some(rows=>rows.length>0)))return settleSnapshotCargoLocksV1(input);
   manifests=[...plans.flatMap(plan=>plan.passes.map(pass=>relative(workspace,pass.manifest).split(sep).join("/"))),...publishedEmitter?[]:[DESCRIPTOR_EMITTER_MANIFEST_V1]];
  } catch {
   input.signal.throwIfAborted();
   return settleSnapshotCargoLocksV1(input);
  }
  return scopedSnapshotLockSettlerV1({manifests,workspaceManifest:(stage,manifest)=>cargoWorkspaceForManifest(stage,manifest).manifest})(input);
 };
}
