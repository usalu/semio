import{repositoryCommandKernelV1,repositoryCommandKernelKeyV1,repositoryCommandKindNestsV1}from"../../../../🏗️build/⌨️command/🧭️selection/🟦️.ts";
import{partitionEntryKeysV1}from"../../../../🏗️build/🏛️sealed/📍️establish/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupDigestV1,releasePartitionPinV1}from"../../../../🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import{implementationModeV1,sealedCurrentCommandV1}from"../../../../🏗️build/🏛️sealed/🟦️.ts";

/** 📌️ Retains a complete previously admitted dependency kernel group for one owned child. */
export async function withStoredDependencyPinV1<T>(root:string,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,run:(environment:Readonly<Record<string,string|undefined>>)=>Promise<T>):Promise<T>{
 const inherited=["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST"];
 if(inherited.some(key=>environment[key]!==undefined)||implementationModeV1(environment)!=="sealed"||sealedCurrentCommandV1(["repo","dependencies","ensure"]))return run(environment);
 signal.throwIfAborted();let held:ReturnType<typeof acquirePartitionGroupV1>|undefined;
 try{const keys=partitionEntryKeysV1(),kernel=repositoryCommandKernelV1(["dependencies","ensure"],environment),required=repositoryCommandKindNestsV1(kernel.kind)?keys.kernels:[repositoryCommandKernelKeyV1(kernel.entry)];held=acquirePartitionGroupV1(root,keys.door,required,undefined);if(held.missing.length){const incomplete=held;held=undefined;releasePartitionPinV1(root,incomplete.token);}}catch{signal.throwIfAborted();}
 if(!held)return run(environment);
 try{signal.throwIfAborted();return await run({...environment,SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:partitionGroupDigestV1(held.group),SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest});}finally{releasePartitionPinV1(root,held.token);}
}
