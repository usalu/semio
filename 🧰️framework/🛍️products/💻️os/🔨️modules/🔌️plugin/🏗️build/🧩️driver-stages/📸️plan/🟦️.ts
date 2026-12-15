import {existsSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {readFactoryShardRosterV1,readPhysicalCargoManifestV1,type FactoryShardV1} from "../../../📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {componentPassPlanV1,componentWorkspacesV1,type ComponentWorkspaceV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import {checkoutSnapshotOriginPathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import type {BuildMode} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🟦️.ts";

/** 🗺️ Discovers the selected component plan in a source image and projects its paths to the origin. */
export function componentSnapshotPlanV1(origin:string,root:string,pluginIds:ReadonlySet<string>,mode:BuildMode){
 return componentSnapshotProjectionV1(origin,root,pluginIds,mode,mode==="prototype",false);
}

/** 🏭️ Projects explicit release factory plan data from a selected source image. */
export function componentSnapshotFactoryReleasePlanV1(origin:string,root:string,pluginIds:ReadonlySet<string>){
 return componentSnapshotProjectionV1(origin,root,pluginIds,"release",true,true);
}

function componentSnapshotProjectionV1(origin:string,root:string,pluginIds:ReadonlySet<string>,mode:BuildMode,factories:boolean,requireFactories:boolean){
 origin=resolve(origin);root=resolve(root);const source={origin,root};
 const toOrigin=(path:string)=>{const distance=relative(root,path);if(isAbsolute(distance)||distance===".."||distance.startsWith(".."+sep))throw Error("Component plan must remain inside its source image");const mapped=checkoutSnapshotOriginPathV1(source,path);if(mapped!==resolve(origin,distance))throw Error("Component plan cannot project its source path");return mapped;};
 const discovered=componentWorkspacesV1(root),prepared=factories?componentSnapshotFactoryInventoryV1(root,pluginIds,discovered):undefined,inventory=prepared?.inventory??discovered,excluded=new Set((prepared?.rosters??[]).map(row=>resolve(root,row.owner.manifest))),plan=componentPassPlanV1(root,pluginIds,mode,inventory,undefined,true);
 if(requireFactories&&(!pluginIds.size||prepared?.rosters.length!==pluginIds.size))throw Error("Exact declared release factory selection required");
 const passes=plan.passes.map(pass=>({...pass,packages:pass.packages.filter(row=>!excluded.has(row.manifest))})).filter(pass=>pass.packages.length);
 return Object.freeze({...plan,passes:passes.map(pass=>Object.freeze({...pass,manifest:toOrigin(pass.manifest),packages:pass.packages.map(row=>Object.freeze({...row,manifest:toOrigin(row.manifest)}))}))});
}

export type ComponentFactoryRosterV1=Readonly<{plugin:string;owner:Readonly<{name:string;manifest:string}>;shards:readonly FactoryShardV1[]}>;

type CargoManifest=Readonly<{package?:Readonly<{name?:unknown;workspace?:unknown;metadata?:Readonly<{component?:Readonly<{package?:unknown}>}>}>;lib?:Readonly<{"crate-type"?:unknown}>;workspace?:unknown}>;

/** 🪪️ Resolves factory declarations and exact members from the source image. */
export function componentSnapshotFactoryRostersV1(root:string,ids:ReadonlySet<string>,inventory:readonly ComponentWorkspaceV1[]=componentWorkspacesV1(root)):readonly ComponentFactoryRosterV1[]{
 return componentSnapshotFactoryInventoryV1(root,ids,inventory).rosters;
}

/** 🏗️ Adds only physically declared prototype factories to the cut-local Cargo inventory. */
function componentSnapshotFactoryInventoryV1(root:string,ids:ReadonlySet<string>,source:readonly ComponentWorkspaceV1[]):Readonly<{inventory:ComponentWorkspaceV1[];rosters:readonly ComponentFactoryRosterV1[]}>{
 const inventory=source.map(row=>({...row,packages:[...row.packages],manifests:{...row.manifests},pluginIds:{...row.pluginIds}})),rosters:ComponentFactoryRosterV1[]=[];
 const relativeManifest=(path:string)=>relative(root,path).split(sep).join("/");
 for(const plugin of ids){
  const discovered=inventory.flatMap((workspace,index)=>workspace.packages.filter(name=>workspace.pluginIds[name]===plugin).map(name=>({name,manifest:relativeManifest(workspace.manifests[name]!),index})));
  let owner:typeof discovered[number]|undefined,shards:readonly FactoryShardV1[]|undefined;
  for(const member of discovered){const decoded=readPhysicalCargoManifestV1(root,member.manifest,runtimeParseTomlV1),declared=readFactoryShardRosterV1(decoded);if(declared!==undefined){if(owner)throw Error("One factory catalog root required");owner=member;shards=declared;}}
  if(!owner){if(discovered.length>1)throw Error("Factory roster required for multiple components");continue;}
  const workspace=inventory[owner.index]!,ownerRow={name:owner.name,manifest:owner.manifest},allowed=new Set(shards!.map(row=>JSON.stringify([row.package,row.manifest])));
  if(discovered.some(member=>member!==owner&&!allowed.has(JSON.stringify([member.name,member.manifest]))))throw Error("Factory roster differs from discovered components");
  const members=[ownerRow];
  for(const shard of shards!){
   const path=resolve(root,shard.manifest),decoded=readPhysicalCargoManifestV1(root,shard.manifest,runtimeParseTomlV1) as CargoManifest,declaredWorkspace=decoded.package?.workspace;
   if(decoded.package?.name!==shard.package||decoded.package?.metadata?.component?.package!=="semio:"+plugin||!Array.isArray(decoded.lib?.["crate-type"])||!decoded.lib["crate-type"].includes("cdylib"))throw Error("Factory Cargo identity and cdylib required");
   if(decoded.workspace!==undefined&&path!==workspace.manifest)throw Error("Factory must share its catalog Cargo workspace");
   let found:string|undefined;
   if(declaredWorkspace!==undefined){if(typeof declaredWorkspace!=="string")throw Error("Factory Cargo workspace required");found=resolve(dirname(path),declaredWorkspace,"Cargo.toml");}
   else for(let dir=dirname(path);;dir=dirname(dir)){const candidate=join(dir,"Cargo.toml");if(candidate===workspace.manifest){found=candidate;break;}if(existsSync(candidate)&&candidate!==path){const local=relativeManifest(candidate);if(local===".."||local.startsWith("../")||isAbsolute(local))throw Error("Factory Cargo workspace outside cut");const ancestor=readPhysicalCargoManifestV1(root,local,runtimeParseTomlV1) as CargoManifest;if(ancestor.workspace!==undefined){found=candidate;break;}}if(dir===root||dirname(dir)===dir)break;}
   if(found!==workspace.manifest)throw Error("Factory must share its catalog Cargo workspace");
   for(const existing of inventory)for(const name of existing.packages)if((name===shard.package||existing.manifests[name]===path)&&(existing!==workspace||name!==shard.package||existing.manifests[name]!==path||existing.pluginIds[name]!==plugin))throw Error("Factory Cargo identity collision");
   if(!workspace.packages.includes(shard.package)){workspace.packages.push(shard.package);workspace.manifests[shard.package]=path;workspace.pluginIds[shard.package]=plugin;}
   members.push({name:shard.package,manifest:shard.manifest});
  }
  factoryRosterMembersV1(ownerRow,members,shards);workspace.packages.sort();rosters.push(Object.freeze({plugin,owner:Object.freeze(ownerRow),shards:shards!}));
 }
 return {inventory,rosters:Object.freeze(rosters)};
}

/** 🏭️ Requires exact declared factory membership and excludes the catalog root from compilation. */
export function factoryRosterMembersV1<T extends Readonly<{name:string;manifest:string}>>(owner:T,members:readonly T[],roster:readonly Readonly<{package:string;manifest:string}>[]|undefined):readonly T[]{
 const keys=members.map(row=>JSON.stringify([row.name,row.manifest])),root=JSON.stringify([owner.name,owner.manifest]);
 if(new Set(keys).size!==keys.length||!keys.includes(root))throw Error("Exact factory catalog root required");
 if(roster===undefined){if(members.length!==1)throw Error("Factory roster required for multiple components");return members;}
 const declared=roster.map(row=>JSON.stringify([row.package,row.manifest]));
 if(!declared.length||new Set(declared).size!==declared.length||declared.includes(root)||keys.length!==declared.length+1||declared.some(key=>!keys.includes(key)))throw Error("Factory roster differs from discovered components");
 const selected=new Set(declared);return members.filter(row=>selected.has(JSON.stringify([row.name,row.manifest])));
}

type ComponentMemberV1=Readonly<{name:string;manifest:string}>;
type ComponentSelectionPlanV1=Readonly<{passes:readonly Readonly<{packages:readonly ComponentMemberV1[]}>[];jobs?:readonly unknown[];stageAfter?:Readonly<Record<string,readonly unknown[]>>}>;
export type IndependentComponentRosterV1=Readonly<{version:1;plugin:string;pass:number;members:readonly ComponentMemberV1[];primary?:string}>;

/** 🧩️ Proves that independent plugin deployments exactly partition the full component plan. */
export function independentComponentRostersV1(ids:ReadonlySet<string>,select:(ids:ReadonlySet<string>)=>ComponentSelectionPlanV1,primaryOf?:(id:string)=>string|undefined):readonly IndependentComponentRosterV1[] {
 const independent=(plan:ComponentSelectionPlanV1)=>(plan.jobs?.length??0)===0&&Object.values(plan.stageAfter??{}).every(rows=>rows.length===0);
 const context=(pass:ComponentSelectionPlanV1["passes"][number])=>{const {packages,...rest}=pass;return JSON.stringify(rest);};
 const full=select(ids),owners=new Map<string,{plugin:string;context:string;member:ComponentMemberV1;primary?:string}>(),names=new Set<string>(),manifests=new Set<string>();
 if(!ids.size||!independent(full))throw Error("Nonempty independent component plan required");
 for(const plugin of ids){
  const single=select(new Set([plugin])),pass=single.passes[0],primary=primaryOf?.(plugin);
  if(!plugin||!independent(single)||single.passes.length!==1||!pass?.packages.length)throw Error("Independent component deployment required: "+plugin);
  if(primary!==undefined&&!pass.packages.some(member=>member.name===primary))throw Error("Component primary must belong to its deployment");
  for(const member of pass.packages){
   if(!member.name||!member.manifest||names.has(member.name)||manifests.has(member.manifest))throw Error("Duplicate or invalid component member");
   names.add(member.name);manifests.add(member.manifest);owners.set(JSON.stringify([member.name,member.manifest]),{plugin,context:context(pass),member,primary});
  }
 }
 const ordered:{version:1;plugin:string;pass:number;members:ComponentMemberV1[];primary?:string}[]=[],byPlugin=new Map<string,typeof ordered[number]>();
 for(const [index,pass] of full.passes.entries())for(const member of pass.packages){
  const key=JSON.stringify([member.name,member.manifest]),owner=owners.get(key);
  if(!owner||owner.context!==context(pass)||JSON.stringify(owner.member)!==JSON.stringify(member))throw Error("Component deployment differs from full plan");
  let roster=byPlugin.get(owner.plugin);
  if(!roster){roster={version:1,plugin:owner.plugin,pass:index,members:[],...(owner.primary===undefined?{}:{primary:owner.primary})};byPlugin.set(owner.plugin,roster);ordered.push(roster);}
  if(roster.pass!==index)throw Error("Component deployment spans passes");
  roster.members.push(member);owners.delete(key);
 }
 if(owners.size||ordered.length!==ids.size)throw Error("Incomplete independent component plan");
 return ordered;
}

/** 🧭 Orders independent plugin selections by their component deployment in the full plan. */
export function independentComponentSelectionsV1(ids:ReadonlySet<string>,select:(ids:ReadonlySet<string>)=>ComponentSelectionPlanV1):readonly ReadonlySet<string>[] {
 return independentComponentRostersV1(ids,select).map(roster=>new Set([roster.plugin]));
}
