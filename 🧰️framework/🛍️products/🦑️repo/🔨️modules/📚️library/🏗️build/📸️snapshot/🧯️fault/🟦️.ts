import {existsSync,lstatSync} from "node:fs";
import {isAbsolute,relative,resolve} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {snapshotTextV1} from "../📖️texts/🟦️.ts";

/** 🧯️ Why a path a command reads is missing from its own source snapshot, an infrastructure fault and never an edit by another process: the snapshot folder itself is gone (`lane-gone`) or the path lies outside the closure the snapshot copies (`outside-closure`). */
export type SnapshotFaultV1=Readonly<{kind:"lane-gone"|"outside-closure";path:string;root:string}>;

/** 🚨️ The error a command raises for a snapshot fault; it carries no `ENOENT` code, so no retry layer takes it for a concurrent edit and the command stops with the precise message at once. */
export class SnapshotFaultErrorV1 extends Error{
 readonly code="snapshot-fault";readonly kind:SnapshotFaultV1["kind"];readonly path:string;
 constructor(fault:SnapshotFaultV1,environment:Readonly<Record<string,string|undefined>>=process.env){
  const languages=environment.SEMIO_LANGUAGE==="de"?["de"] as const:environment.SEMIO_LANGUAGE==="en"?["en"] as const:["en","de"] as const;
  super(languages.map(language=>snapshotTextV1(language,fault.kind==="lane-gone"?"fault.lane-gone":"fault.outside-closure",{path:fault.path,root:fault.root})).join("\n"));
  this.name="SnapshotFaultErrorV1";this.kind=fault.kind;this.path=fault.path;
 }
}

/** 🔎️ Classifies a path that a command running on a source snapshot could not read: nothing outside a snapshot run or when the path is missing from the live tree too (a genuinely absent file), `lane-gone` when the snapshot root has vanished, `outside-closure` when the live tree has the path and the snapshot does not. A snapshot never moves while its lease is held, so these are the only ways a path of the checkout can be absent from it.
 * @see ../🔒️lease/🟦️.ts */
export function snapshotFaultOfV1(environment:Readonly<Record<string,string|undefined>>,path:string):SnapshotFaultV1|undefined{
 const names=policy.environment,marker=environment[names.marker],live=environment[names.liveRoot],root=environment.SEMIO_WORKSPACE_ROOT;
 if(marker===undefined||live===undefined||root===undefined)return undefined;
 if(!existsSync(root))return {kind:"lane-gone",path,root};
 const inside=relative(root,resolve(root,path));
 if(inside===""||inside.startsWith("..")||isAbsolute(inside))return undefined;
 const present=(base:string):boolean=>{try{lstatSync(resolve(base,inside));return true;}catch{return false;}};
 return !present(root)&&present(live)?{kind:"outside-closure",path,root}:undefined;
}
