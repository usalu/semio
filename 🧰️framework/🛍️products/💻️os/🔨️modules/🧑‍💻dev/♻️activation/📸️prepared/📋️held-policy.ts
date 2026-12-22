import schema from "./🧬️held-policy.json" with {type:"json"};
import {componentOwnerRootV1} from "../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import type {DevPrototypeComponentV1} from "../../🧩️contribution/🧬️schema/🟦️.ts";
const policy=schema.definitions.Policy.const;
const requiresCompleteScope=(scope?:string):boolean=>scope!==undefined&&policy.completeSourceCutScopes.includes(scope);
/** 🧩️ Requires the declared held boot to succeed before activation. */
export function preparedBootCompleteV1(variant:string,failed:number,scope?:string):boolean {
 return failed===0||!(policy.completeBootVariants.includes(variant)||requiresCompleteScope(scope));
}
/** 🔒️ Requires every component of a held boot to be staged exactly once and current. */
export function preparedActivationCompleteV1(variant:string,selected:readonly string[],session:readonly string[],prepared:readonly string[],sources:readonly string[],scope?:string):boolean {
 if(!policy.completeCurrentVariants.includes(variant)&&!requiresCompleteScope(scope))return true;
 const wanted=new Set(selected),seen=new Set(session),ready=new Set(prepared);
 return wanted.size>0&&wanted.size===selected.length&&seen.size===session.length&&ready.size===prepared.length
  &&selected.length===session.length&&selected.length===prepared.length&&sources.length===session.length
  &&selected.every(id=>seen.has(id)&&ready.has(id))&&sources.every(source=>source==="current");
}
type SourceComponent=Readonly<{pluginId:string;packageId:string;packageName:string;directoryName:string;cratePath:string}>;
/** 📂️ Resolves the captured owner folder of a staged component: its own facet, or the declared prototype crate inside that owner. */
export function preparedSourceOwnerRootV1(target:SourceComponent,source:SourceComponent,prototype?:Pick<DevPrototypeComponentV1,"pluginId"|"componentPackageId"|"productionPackage"|"alternatePackage"|"manifest">):string {
 const root=componentOwnerRootV1(source.cratePath);
 if(target.pluginId!==source.pluginId||target.packageId!==source.packageId||target.directoryName!==source.directoryName)throw Error("Exact prepared source component required");
 if(target.cratePath===source.cratePath&&target.packageName===source.packageName)return root;
 const parts=target.cratePath.split("/");
 if(!prototype||prototype.pluginId!==source.pluginId||prototype.componentPackageId!==source.packageId||prototype.productionPackage!==source.packageName||prototype.alternatePackage!==target.packageName||prototype.manifest!==target.cratePath+"/Cargo.toml"||!target.cratePath.startsWith(root+"/")||parts.at(-2)!=="📦️packages"||parts.at(-1)!=="🦀️rust")throw Error("Declared prepared prototype component required");
 return parts.at(-3)==="🧩️component"?componentOwnerRootV1(target.cratePath):parts.slice(0,-2).join("/");
}
