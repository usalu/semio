import {fileURLToPath} from "node:url";
import {closeSync,constants,fstatSync,openSync} from "node:fs";
import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import contentStoreSchemaV1 from "../../../🏛️sealed/🌳️state/🧬️schema/🔣️.json" with {type:"json"};
import closure from "../../../📥️source/🔏️closure/🧬️schema/🔣️.json" with {type:"json"};
import {repositoryCommandKernelKeyV1} from "../../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import {holdInheritedPartitionPinV1,partitionPinPortsV1,pinnedCommandEnvironmentV1,resolvePartitionPinV1} from "../../../🏛️sealed/📍️establish/🟦️.ts";
import {scopedPinEnvironmentV1} from "../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {partitionDigestVariableV1,partitionGroupDigestV1,partitionRootOfV1,readPartitionPinV1,releasePartitionPinV1,type PartitionGroupV1} from "../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {readSealedLoaderV1,sealedEntryOfV1} from "../../../🏛️sealed/🟦️.ts";
import {SEALED_WORKSPACE_ROOT_VARIABLE_V1} from "../../../🏛️sealed/🏠️workspace/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

const runtimeEntry=()=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/⚙️runtime/🟦️.ts",import.meta.url)));
const runtimeOf=(group:PartitionGroupV1)=>group.kernels.find(pointer=>pointer.entry===runtimeEntry());
type Environment=Readonly<Record<string,string|undefined>>;

/** 🧊️ Authenticates the live sealed runtime pin held by the parent of the dedicated child. */
export function requireRetainedRustWorkerPartitionV1(workspace:string,environment:Environment,implementation:string):void{
 const scoped=scopedPinEnvironmentV1(environment),token=scoped.SEMIO_SEALED_PARTITION_PIN,root=partitionRootOfV1(workspace,scoped);
 const group=token&&readPartitionPinV1(root,token);
 if(!group||scoped[partitionDigestVariableV1]!==partitionGroupDigestV1(group)||runtimeOf(group)?.digest!==implementation)throw Error("Exact sealed retained Rust worker partition required");
}

/** 📌️ Retains the exact requested runtime kernel and opens its immutable loader input for the action child. */
export function holdRetainedRustWorkerLaunchV1(workspace:string,environment:Environment,implementation:string){
 const scoped=scopedPinEnvironmentV1(environment),root=partitionRootOfV1(workspace,scoped);
 const resolution=holdInheritedPartitionPinV1(root,scoped,resolvePartitionPinV1(scoped,partitionPinPortsV1(root)));
 if("refusal"in resolution||!resolution.lease)throw Error("Retained Rust worker sealed partition unavailable");
 const {lease,group}=resolution;
 let snapshotDescriptor:number|undefined,disposed=false;
 const dispose=()=>{
  if(disposed)return;
  disposed=true;
  try{if(snapshotDescriptor!==undefined)closeSync(snapshotDescriptor);}finally{releasePartitionPinV1(root,lease);}
 };
 try{
  const pointer=runtimeOf(group);
  if(!pointer||pointer.digest!==implementation)throw Error("Exact requested retained Rust runtime unavailable");
  const entry=sealedEntryOfV1(root,pointer.entry),loader=readSealedLoaderV1(entry,pointer);
  if(loader===undefined)throw Error("Retained Rust worker sealed loader unavailable");
  snapshotDescriptor=openSync(entry.snapshot(pointer.digest),constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  const snapshot=fstatSync(snapshotDescriptor);
  if(!snapshot.isFile()||snapshot.size<1||snapshot.size>closure.definitions.Policy.const.maximumSnapshotBytes)throw Error("Bounded sealed retained Rust runtime required");
  const args=capturedLoaderArgumentsV1(loader,[pointer.digest,policy.role],entry.directory);
  if(!capturedCommandLineFitsV1(process.execPath,args))throw Error("Bounded retained Rust worker command line required");
  const pinned=pinnedCommandEnvironmentV1(scoped,resolution,root);
  return Object.freeze({argv:Object.freeze([process.execPath,...args]),snapshotDescriptor,dispose,environment:Object.freeze({
   ...pinned,[SEALED_WORKSPACE_ROOT_VARIABLE_V1]:workspace,[contentStoreSchemaV1.definitions.Policy.const.contentsEnvironment]:entry.store,[partitionDigestVariableV1]:partitionGroupDigestV1(group),SEMIO_SEALED_DOOR_DIGEST:group.door.digest,SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_SELF_REINSTALL:"off",
  })});
 }catch(error){dispose();throw error;}
}
