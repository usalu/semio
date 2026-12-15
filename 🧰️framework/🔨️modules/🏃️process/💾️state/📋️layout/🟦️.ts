import storageSchema from"../../📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with { type: "json" };
import{join,resolve,relative,sep,isAbsolute}from"node:path";
import{requireMaterializedPathV1}from"../../🔒️leases/🟦️.ts";
import schema from"../🧬️schema/🔣️.json" with { type: "json" };
const mountDirectory=storageSchema.definitions.ImageProtocol.const.mountDirectory;
const policy=Object.freeze({...schema.definitions.Policy.const}),handoff=Object.freeze({...schema.definitions.HandoffLayout.const});
/** 📏️ Captures the finite non-recomputable development envelope independently of public schema DATA. */
export function persistentStatePolicyV1():Readonly<typeof policy>{return policy;}
/** ⚖️ Leaves exact state backing and metadata charged inside the existing partition. */
export function persistentStateArtifactBudgetV1(filesystemBytes:number):number{if(!Number.isSafeInteger(filesystemBytes)||filesystemBytes<=policy.chargeBytes)throw Error("Persistent state requires a disjoint artifact budget");return filesystemBytes-policy.chargeBytes;}
/** 🏛️ Admits only a parent whose root and physical capacity are its own and whose workspace holds the exact charge; the artifact budget is disjoint from the charge and never bounds it. */
export function isPersistentParentEnvelopeV1(parentPolicy:Readonly<{root:string;capacityBytes:number;maximumWorkspaceBytes:number}>,parent:Readonly<{root:string;maximumPhysicalBytes:number}>):boolean{return parentPolicy.root===parent.root&&parentPolicy.capacityBytes===parent.maximumPhysicalBytes&&parentPolicy.maximumWorkspaceBytes>=policy.chargeBytes;}
/** 🗂️ Resolves one canonical development namespace across build intents without opening it: the state image and its binding records live under the authenticated parent root. */
export function persistentStateLayoutV1(parentRoot:string):Readonly<{directory:string;root:string;binding:string;intent:string;data:string}>{const parent=requireMaterializedPathV1(resolve(parentRoot)),directory=requireMaterializedPathV1(join(parent,policy.directory)),root=requireMaterializedPathV1(join(directory,mountDirectory));const binding=requireMaterializedPathV1(join(parent,policy.binding)),intent=requireMaterializedPathV1(join(parent,policy.intent));requireMaterializedPathV1(binding+".new");requireMaterializedPathV1(intent+".new");return Object.freeze({directory,root,binding,intent,data:requireMaterializedPathV1(join(root,policy.dataDirectory))});}

/** 🤝️ Resolves every handoff transaction path beside the state binding records under the authenticated parent root, without opening them. */
export function persistentStateHandoffLayoutV1(parentRoot:string):Readonly<{intent:string;charge:string;stage:string;acceptance:string;nativeReceipt:string;settlement:string;releaseIntent:string;released:string;completed:string}>{const parent=requireMaterializedPathV1(resolve(parentRoot)),paths=Object.fromEntries(Object.entries(handoff).map(([name,file])=>[name,requireMaterializedPathV1(join(parent,file))]))as{intent:string;charge:string;stage:string;acceptance:string;nativeReceipt:string;settlement:string;releaseIntent:string;released:string;completed:string};for(const[name,path]of Object.entries(paths))if(name!=="stage")requireMaterializedPathV1(path+".new");return Object.freeze(paths);}

/** 🛑️ Excludes every pending or staged handoff from ordinary State admission. */
export function requireNoPersistentStateHandoffV1(present:readonly boolean[]):void{if(present.length!==15||present.some(value=>value!==false))throw Error("Persistent State handoff must settle before ordinary admission");}

/** 🛡️ Keeps non-recomputable state and its binding records outside recomputable publication or restore targets. */
export function requireRecomputableStatePathV1(root:string,path:string):string{root=resolve(root);path=resolve(path);const layout=persistentStateLayoutV1(root),paths=persistentStateHandoffLayoutV1(root),reserved=[layout.directory,layout.binding,layout.intent,layout.binding+".new",layout.intent+".new",...Object.entries(paths).flatMap(([name,path])=>name==="stage"?[path]:[path,path+".new"])],contains=(parent:string,child:string)=>{const suffix=relative(parent.toLowerCase(),child.toLowerCase());return !suffix||!isAbsolute(suffix)&&suffix!==".."&&!suffix.startsWith(".."+sep);};if(reserved.some(item=>contains(item,path)||contains(path,item)))throw Error("Persistent state is excluded from recomputable artifacts");return path;}
