import{fileURLToPath}from"node:url";
import{repositoryCommandKernelKeyV1}from"../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import kernelSchema from"../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import{readSealedPointerV1,sealedEntryOfV1,sealedPolicyV1,type SealedPolicyV1}from"../🟦️.ts";
import{pinOwnerTokenV1,pinScopePolicyV1}from"../🪪️pin-scope/🟦️.ts";
import{acquirePartitionGroupV1,adoptPartitionPinV1,partitionDigestVariableV1,partitionGroupDigestV1,partitionGroupV1,partitionRootVariableV1,readPartitionPinV1,repinPartitionGroupV1,type PartitionGroupV1}from"../🔀️partition/📌️retention/🟦️.ts";

/** 🔖️ The variable that names the door a pin was taken from; a kernel refuses a pin whose door is another one. */
const doorDigestVariableV1="SEMIO_SEALED_DOOR_DIGEST";
/** 🔖️ The variable that carries the pin token from a process to the processes it starts. */
const pinVariableV1="SEMIO_SEALED_PARTITION_PIN";
/** 🎫️ A pin held by this process for one command: the token to release and the exact group it names. */
export type PartitionLeaseV1=Readonly<{token:string;group:PartitionGroupV1}>;
/** 🔌️ The effects of resolving a pin: reading an inherited token, restoring a lost group by digest and pinning the promoted group of the store as a front door does. */
export type PartitionPinPortsV1=Readonly<{read(token:string):PartitionGroupV1|undefined;repin(digest:string):PartitionLeaseV1|undefined;establish():PartitionLeaseV1|undefined}>;
/** 🧭️ How a command came by its pin: `inherited` from the process that started it, `restored` from the exact group digest it inherited, `established` by this process itself because no sealed front door started it (the workspace route, the script route and any process that runs the build script directly). */
export type PartitionPinRouteV1="inherited"|"restored"|"established";
/** 📋️ The answer of the resolution: a pin with the way it was obtained, or the text id of the refusal. */
export type PartitionPinResolutionV1=Readonly<{route:PartitionPinRouteV1;group:PartitionGroupV1;lease?:string}>|Readonly<{refusal:"pinLost"|"pinAbsent"}>;

/** 🪪️ Decides where the pin of one command comes from, in this order: the inherited token while its group is still pinned, the exact inherited group digest, and only when the process inherited neither a token nor a digest (it did not start from a sealed front door, so nothing was ever pinned for it) a pin of its own. A token or digest that cannot be honoured is refused and never replaced by a moving pointer, so the same-snapshot guarantee of every inheriting command holds. Neutral vectors: `🧪️tests/🔣️.json`.
 * @see ../📥️execution/🟦️.ts the command that resolves its pin, ../🚦️trampoline/🟦️.ts the front door that pins for its own children */
export function resolvePartitionPinV1(environment:Readonly<Record<string,string|undefined>>,ports:PartitionPinPortsV1):PartitionPinResolutionV1{
 const token=environment[pinVariableV1],digest=environment[partitionDigestVariableV1],held=token?ports.read(token):undefined;
 if(held)return{route:"inherited",group:held};
 const restored=digest?ports.repin(digest):undefined;
 if(restored)return{route:"restored",group:restored.group,lease:restored.token};
 if(token)return{refusal:"pinLost"};
 if(digest)return{refusal:"pinAbsent"};
 const own=ports.establish();
 return own?{route:"established",group:own.group,lease:own.token}:{refusal:"pinAbsent"};
}

/** 🫴️ Makes the command a holder of its own: a command that inherited a pin keeps the snapshots it runs from only while the process that pinned them lives, so it registers its own lease (released with the command) before it relies on the group; a pin that vanished in between is refused as lost, never replaced by a moving pointer. A lease obtained here by restoring or establishing is already the command's own.
 * @see ./🧪️tests/🫴️lifetime.ts the law */
export function holdInheritedPartitionPinV1(root:string,environment:Readonly<Record<string,string|undefined>>,resolution:PartitionPinResolutionV1,policy:SealedPolicyV1=sealedPolicyV1):PartitionPinResolutionV1{
 const token=environment[pinVariableV1];
 if("refusal"in resolution||resolution.route!=="inherited"||!token)return resolution;
 try{return{route:"inherited",group:resolution.group,lease:adoptPartitionPinV1(root,token,policy)};}catch{return{refusal:"pinLost"};}
}

/** 🌳️ The environment the pinned command starts with: a lease replaces the inherited token and names the store `root` that holds it, and a pin this process established also names its group and door so the kernel authenticates it like one a front door handed down. */
export function pinnedCommandEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,resolution:Extract<PartitionPinResolutionV1,{route:PartitionPinRouteV1}>,root:string):Readonly<Record<string,string|undefined>>{
 if(resolution.lease===undefined)return environment;
 const lease={...environment,[pinVariableV1]:resolution.lease,[partitionRootVariableV1]:root,[pinScopePolicyV1.owner]:pinOwnerTokenV1()};
 return resolution.route==="established"?{...lease,[partitionDigestVariableV1]:partitionGroupDigestV1(resolution.group),[doorDigestVariableV1]:resolution.group.door.digest}:lease;
}

/** 🔑️ The entries of the group a front door pins, keyed by their path below the repository root that owns this module: the same keys on the live tree and on a source snapshot of it, whatever the working directory.
 * @see ./🧪️tests/🟦️.ts */
export function partitionEntryKeysV1():Readonly<{door:string;kernels:readonly string[]}>{
 return Object.freeze({door:repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚪️entry/🟦️.ts",import.meta.url))),kernels:Object.values(kernelSchema.properties.kernels.const).map(path=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../⌨️command/"+path,import.meta.url))))});
}

/** 📍️ Pins, for this process, the group a front door would run (its entries are keyed by their path below the repository root that owns this module, never below `root`, which on a source snapshot is another tree): the promoted door with every verb kernel, or the last usable group of the store. It promotes nothing and never reads the live tree; undefined when the store holds no coherent group. */
export function establishPartitionPinV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):PartitionLeaseV1|undefined{
 const{door,kernels}=partitionEntryKeysV1();
 const pointers=[door,...kernels].map(entry=>readSealedPointerV1(sealedEntryOfV1(root,entry,policy))),complete=pointers.every(value=>value!==undefined);
 try{const admission=acquirePartitionGroupV1(root,door,kernels,complete?partitionGroupV1(pointers[0]!,pointers.slice(1) as never):undefined,policy);return{token:admission.token,group:admission.group};}catch{return undefined;}
}

/** 🔌️ The ports of the real store for one workspace. */
export const partitionPinPortsV1=(root:string,policy:SealedPolicyV1=sealedPolicyV1):PartitionPinPortsV1=>({read:token=>readPartitionPinV1(root,token,policy),repin:digest=>repinPartitionGroupV1(root,digest,policy),establish:()=>establishPartitionPinV1(root,policy)});
