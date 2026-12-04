import {isAbsolute,relative,resolve,sep} from "node:path";
import {componentPassPlanV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import {checkoutSnapshotOriginPathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import type {BuildMode} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🟦️.ts";

/** 🗺️ Discovers the selected component plan in a source image and projects its paths to the origin. */
export function componentSnapshotPlanV1(origin:string,root:string,pluginIds:ReadonlySet<string>,mode:BuildMode){
 origin=resolve(origin);root=resolve(root);const source={origin,root};
 const toOrigin=(path:string)=>{const distance=relative(root,path);if(isAbsolute(distance)||distance===".."||distance.startsWith(".."+sep))throw Error("Component plan must remain inside its source image");const mapped=checkoutSnapshotOriginPathV1(source,path);if(mapped!==resolve(origin,distance))throw Error("Component plan cannot project its source path");return mapped;};
 const plan=componentPassPlanV1(root,pluginIds,mode);
 return Object.freeze({...plan,passes:plan.passes.map(pass=>Object.freeze({...pass,manifest:toOrigin(pass.manifest),packages:pass.packages.map(row=>Object.freeze({...row,manifest:toOrigin(row.manifest)}))}))});
}

type ComponentSelectionPlanV1=Readonly<{passes:readonly Readonly<{packages:readonly unknown[]}>[];jobs?:readonly unknown[];stageAfter?:Readonly<Record<string,readonly unknown[]>>}>;

/** 🧩️ Projects a full independent component plan to exact singleton selections in pass order. */
export function independentComponentSelectionsV1(ids:ReadonlySet<string>,select:(ids:ReadonlySet<string>)=>ComponentSelectionPlanV1):readonly ReadonlySet<string>[] {
 const independent=(plan:ComponentSelectionPlanV1)=>(plan.jobs?.length??0)===0&&Object.values(plan.stageAfter??{}).every(rows=>rows.length===0);
 const full=select(ids),byPass=new Map<string,ReadonlySet<string>>();
 if(!ids.size||!independent(full))throw Error("Nonempty independent component plan required");
 for(const id of ids){
  const selection=new Set([id]),single=select(selection),pass=single.passes[0];
  if(!independent(single)||single.passes.length!==1||pass?.packages.length!==1)throw Error(`Independent singleton component plan required: ${id}`);
  const key=JSON.stringify(pass);
  if(byPass.has(key))throw Error("Duplicate singleton component plan");
  byPass.set(key,selection);
 }
 const ordered:ReadonlySet<string>[]=[];
 for(const pass of full.passes)for(const pkg of pass.packages){
  const key=JSON.stringify({...pass,packages:[pkg]}),selection=byPass.get(key);
  if(!selection)throw Error("Singleton component plan differs from full plan");
  ordered.push(selection);
  byPass.delete(key);
 }
 if(byPass.size)throw Error("Incomplete independent component plan");
 return ordered;
}
