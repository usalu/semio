import{fileURLToPath}from"node:url";
import{capturedCommandLineFitsV1,capturedLoaderArgumentsV1}from"../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{repositoryCommandKernelKeyV1}from"../../../⌨️command/🧭️selection/🔑️key/🟦️.ts";
import selection from"../../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import{readSealedLoaderV1,readSealedPointerV1,sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1,type SealedPolicyV1}from"../../🟦️.ts";
import{partitionPinPortsV1,pinnedCommandEnvironmentV1,resolvePartitionPinV1}from"../../📍️establish/🟦️.ts";
import{partitionRootOfV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{runSealedDoorV1}from"../../🚦️trampoline/🚀️launch/🟦️.ts";
import{relaySupervisionV1}from"../../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";

const doorRuleV1=selection.properties.door.const,ownKeyV1=repositoryCommandKernelKeyV1(fileURLToPath(import.meta.url)),ownPathV1="🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts";

/** 🔑️ The entry of the kernel the door enters: the one the trampoline pinned for the command (`kernelVariable`), else the default kernel that the pin of a door without a trampoline holds, keyed below the repository root like every entry of a group (the key of this module without its own path below the build library, then the kernel directory).
 * @see ../../../⌨️command/🧭️selection/🧬️schema/🔣️.json `door` */
export function doorKernelEntryV1(environment:Readonly<Record<string,string|undefined>>):string{
 const named=environment[doorRuleV1.kernelVariable];
 return named!==undefined&&named!==""?named:ownKeyV1.slice(0,ownKeyV1.length-ownPathV1.length)+"⌨️command/"+selection.properties.kernels.const[doorRuleV1.defaultKernel as keyof typeof selection.properties.kernels.const];
}

/** 🧪️ The self-check of a candidate door (the promotion sets `selfCheckVariable` of the check policy for its commands): the launcher proves itself by starting the kernel its store holds under the check argument, which authenticates the snapshot and the loader exactly as a command start does; it never runs a command, because a command needs the door role of a kernel that the store may hold only in an older generation while the kernels are promoted with the door. A store without a kernel yet has nothing to enter, and the group that holds it is proven by the promotion that commits it.
 * @see ../../📤️promotion/🟦️.ts the self-check, ../../🧬️schema/🔣️.json `check.selfCheckVariable` */
async function checkDoorKernelV1(workspace:string,environment:NodeJS.ProcessEnv,policy:SealedPolicyV1):Promise<number>{
 const languages=sealedLanguagesV1(environment,policy),entry=doorKernelEntryV1(environment),kernelStore=sealedEntryOfV1(workspace,entry,policy),pointer=readSealedPointerV1(kernelStore);
 if(pointer===undefined)return 0;
 const loader=readSealedLoaderV1(kernelStore,pointer);
 if(loader===undefined)throw Error(sealedTextV1(languages,"partitionIncomplete",{entry},policy));
 return await runSealedDoorV1({launch:capturedLoaderArgumentsV1(loader,[pointer.digest,policy.check.argument+pointer.digest],kernelStore.directory),snapshotPath:kernelStore.snapshot(pointer.digest),root:workspace,environment,readsGraph:false,reported:false,startReportMilliseconds:policy.startReportMilliseconds})??1;
}

/** 🚀️ Enters the pinned kernel of the command under the door role with the command line behind it, from the exact snapshot and loader its pinned group holds, and answers the exit status it ends with. The door owns no other way to a command: nothing of a command family is imported here, so the closure of the door stays what every command needs to start. A pin that is lost, a group without the kernel, an incomplete store entry or a door the pin does not name is refused in both languages, as for a command that starts its own kernel. It stands between the trampoline and the kernel and holds no restart loop, so it passes the supervision of the trampoline on.
 * @see ../../📥️execution/🟦️.ts the command that starts its kernel with an invocation, ../../../🚪️door/🎭️kernel/🟦️.ts the role */
export async function runDoorKernelV1(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,policy:SealedPolicyV1=sealedPolicyV1):Promise<number>{
 if(environment[policy.check.selfCheckVariable]==="1")return checkDoorKernelV1(workspace,environment,policy);
 const languages=sealedLanguagesV1(environment,policy),entry=doorKernelEntryV1(environment),store=partitionRootOfV1(workspace,environment),resolution=resolvePartitionPinV1(environment,partitionPinPortsV1(store,policy));
 if("refusal"in resolution)throw Error(sealedTextV1(languages,resolution.refusal,{},policy));
 try{
  const pinned=relaySupervisionV1(pinnedCommandEnvironmentV1(environment,resolution,store)),pointer=resolution.group.kernels.find(value=>value.entry===entry),kernelStore=sealedEntryOfV1(store,entry,policy);
  if(!pointer)throw Error(sealedTextV1(languages,"partitionKernelMissing",{entry},policy));
  const loader=readSealedLoaderV1(kernelStore,pointer);
  if(loader===undefined)throw Error(sealedTextV1(languages,"partitionIncomplete",{entry},policy));
  if(resolution.group.door.digest!==pinned.SEMIO_SEALED_DOOR_DIGEST)throw Error(sealedTextV1(languages,"pinDisagrees",{},policy));
  const launch=capturedLoaderArgumentsV1(loader,[pointer.digest,doorRuleV1.role,...argv],kernelStore.directory);
  if(!capturedCommandLineFitsV1(process.execPath,launch,policy.maximumCommandLineCharacters))throw Error(sealedTextV1(languages,"commandPublicationBounded",{},policy));
  return await runSealedDoorV1({launch,snapshotPath:kernelStore.snapshot(pointer.digest),root:workspace,environment:pinned as NodeJS.ProcessEnv,readsGraph:false,reported:false,startReportMilliseconds:policy.startReportMilliseconds})??1;
 }finally{if(resolution.lease)releasePartitionPinV1(store,resolution.lease,policy);}
}
