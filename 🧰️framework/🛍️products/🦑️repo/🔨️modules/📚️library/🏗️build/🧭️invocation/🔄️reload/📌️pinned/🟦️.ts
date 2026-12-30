/** 📌️ The successor of a host service that was started with a pinned tool set: the newest published set, once it holds other service code and nobody uses the service. Every background service on a worker is pinned, so without this none of them ever took new code by itself.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py the independent model
 * @see ../🟦️.ts `hostReloadIdentityV1`, the caller */
import {relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {repositoryCommandPartitionPlanV1} from "../../../⌨️command/🧭️selection/🟦️.ts";
import {repositoryCommandKernelKeyV1} from "../../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import kernels from "../../../⌨️command/🧭️selection/🧬️schema/🔣️.json" with {type:"json"};
import {readSealedPointerV1,sealedEntryOfV1,sealedPolicyV1,type SealedPointerV1,type SealedPolicyV1} from "../../../🏛️sealed/🟦️.ts";
import {partitionGroupDigestV1,partitionGroupV1,partitionUnusableV1,type PartitionGroupV1} from "../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {hostServiceRevisionPathsV1} from "../../🛰️plan/🟦️.ts";
import {sealedServiceRevisionV1} from "../🔖️equivalent/🟦️.ts";
import {hostAvailableBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,library=fileURLToPath(new URL("../../../",import.meta.url));

/** 📂️ The files of the code a pinned service runs on, relative to the build library: those of the host policy, the clean-up of the store and the cache endpoint, with what they import. */
export const pinnedServicePathsV1=():readonly string[]=>hostServiceRevisionPathsV1(undefined,policy.alsoServiceCode);

/** 🪞️ One side of the comparison: the snapshot of the program the service runs and the digest of the service code in it (`null` without a receipt). */
export type PinnedSideV1=Readonly<{snapshot:string;revision:string|null}>;
/** 🧾️ What the decision knows (`Facts` of the schema). */
export type PinnedFactsV1=Readonly<{running:PinnedSideV1;next:PinnedSideV1|null;failing:boolean;idle:boolean;room:boolean}>;

/** ⚖️ Whether the service gives way: `same` keeps it, `incomplete`, `waiting` and `crowded` keep it and say why, `renew` replaces it. A service that keeps failing takes any newer snapshot. Pure.
 * @see ./🧪️vectors.json */
export function pinnedRenewalV1({running,next,failing,idle,room}:PinnedFactsV1):"same"|"incomplete"|"waiting"|"crowded"|"renew"{
 if(next===null)return "incomplete";
 if(next.snapshot===running.snapshot||!failing&&running.revision!==null&&next.revision===running.revision)return "same";
 return !idle?"waiting":room?"renew":"crowded";
}

const entryOf=(name:keyof typeof kernels.properties.kernels.const):string=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/"+kernels.properties.kernels.const[name],import.meta.url)));

/** 🧩️ The program that holds the service code. */
export const pinnedServiceEntryV1=():string=>entryOf("utility");

/** 🧩️ The programs `repo service host start` loads when nothing is pinned: the set the successor will name itself by.
 * @see ../../../🏛️sealed/🚦️trampoline/🟦️.ts `trampolineKernelEntriesV1` */
export function pinnedSuccessorEntriesV1():readonly string[]{
 const plan=repositoryCommandPartitionPlanV1(policy.successorCommand,{});
 return plan.requiresAllKernels?(Object.keys(kernels.properties.kernels.const) as (keyof typeof kernels.properties.kernels.const)[]).map(entryOf):[repositoryCommandKernelKeyV1(plan.entry)];
}

/** 🪑️ Whether this machine has room for a second service now; an unknown reading leaves the answer to the admission of the start. */
export const pinnedSuccessorRoomV1=(available:number|undefined=hostAvailableBytesV1()):boolean=>available===undefined||available>=policy.successorMegabytes*1048576;

/** 🔭️ The look for a successor of the service `running` that holds `group` of the store at `root`: `{implementation}` names the set to run, `blocked` why it does not run yet. Whether a set loads is asked once per set, a snapshot on disk never changes. */
export function createPinnedSuccessorV1({root,group,running,entry=pinnedServiceEntryV1(),entries=pinnedSuccessorEntriesV1(),sealed=sealedPolicyV1,paths=pinnedServicePathsV1().map(path=>relative(resolve(root),resolve(library,path)).split(sep).join("/")),room=pinnedSuccessorRoomV1}:Readonly<{root:string;group:PartitionGroupV1;running:string;entry?:string;entries?:readonly string[];sealed?:SealedPolicyV1;paths?:readonly string[];room?:()=>boolean}>):(failing:boolean,idle:boolean)=>Readonly<{implementation:string;blocked?:string}>{
 const text=(row:Readonly<{en:string;de:string}>,detail="")=>`${row.en}${detail} / ${row.de}${detail}`,own=group.kernels.find(pointer=>pointer.entry===entry),store=sealedEntryOfV1(resolve(root),entry,sealed);
 const side=(digest:string):PinnedSideV1=>({snapshot:digest,revision:sealedServiceRevisionV1(root,store,digest,paths)??null});
 let checked:{digest:string;reason:string|undefined}|undefined,before:PinnedSideV1|undefined;
 return(failing,idle)=>{
  if(own===undefined)return{implementation:running};
  const pointer=(name:string):SealedPointerV1|undefined=>readSealedPointerV1(sealedEntryOfV1(resolve(root),name,sealed)),newest=pointer(entry);
  before??=side(own.digest);
  const verdict=pinnedRenewalV1({running:before,next:newest===undefined?null:newest.digest===own.digest?before:side(newest.digest),failing,idle,room:!idle||room()});
  if(verdict==="same")return{implementation:running};
  if(verdict==="incomplete")return{implementation:running,blocked:text(policy.incomplete)};
  const door=pointer(group.door.entry),members=entries.map(pointer);
  if(door===undefined||members.some(value=>value===undefined))return{implementation:running,blocked:text(policy.incomplete)};
  const candidate=partitionGroupV1(door,members as SealedPointerV1[]),implementation=partitionGroupDigestV1(candidate);
  if(implementation===running)return{implementation:running};
  if(verdict==="waiting")return{implementation,blocked:text(policy.waiting)};
  if(verdict==="crowded")return{implementation,blocked:text(policy.crowded)};
  if(checked?.digest!==implementation){const fault=partitionUnusableV1(root,candidate,sealed);checked={digest:implementation,reason:fault===undefined?undefined:text(policy.unusable,` (${fault.kind}, ${fault.entry.split("/").slice(-2).join("/")})`)};}
  return checked.reason===undefined?{implementation}:{implementation,blocked:checked.reason};
 };
}
