import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{prepareRepoCpuProfileArgumentsV1}from"../../⏱️profile/📊️cpu/🟨️.mjs";
import{withDependencyReadmissionV1}from"../../📥️source/🔏️closure/🔁️dependencies/🟦️.ts";
import closureSchema from"../../📥️source/🔏️closure/🧬️schema/🔣️.json"with{type:"json"};
import{profileMarkV1}from"../../⏱️profile/🟨️.mjs";
import{runOwnedCommand,writeOwnedCommandOutputV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,requireIssuedScriptInvocationV1,scriptResourceProcessEnvironmentV1,scriptInvocationBudget,withIssuedResourceOperationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{relative}from"node:path";
import{fileURLToPath}from"node:url";
import{readSealedLoaderV1,readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1}from"../🟦️.ts";
import contentStoreSchemaV1 from"../🌳️state/🧬️schema/🔣️.json"with{type:"json"};
import{partitionRootOfV1,readPartitionPinV1,releasePartitionPinV1}from"../🔀️partition/📌️retention/🟦️.ts";
import{childPinEnvironmentV1,scopedPinEnvironmentV1}from"../🪪️pin-scope/🟦️.ts";
import{holdInheritedPartitionPinV1,partitionPinPortsV1,pinnedCommandEnvironmentV1,resolvePartitionPinV1}from"../📍️establish/🟦️.ts";
export{implementationProcessEnvironmentV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{implementationProcessEnvironmentV1,withRecapturedSnapshotV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";

/** 🚦️ Runs one command of the build tool from the snapshot of the partition its front door pinned (the same snapshot, digest and loader the front door itself runs from): the live tree is never captured for a command, so a peer's edit during the run reaches no command, task or child that inherits the pin. A pin is resolved in the store that holds it (`SEMIO_SEALED_PARTITION_ROOT`, else the checkout), never in the store of the checkout the command works for, which on a source snapshot is another one. A pin that vanished while the command waited is pinned again from the exact group digest it inherited (the same snapshots, never a moving pointer); a process that no sealed front door started (the workspace route, the script route, a direct run of the build script) inherited neither and pins the promoted group itself, as a front door does for its children; a command that cannot obtain a pin is refused with an actionable bilingual text.
 * @see ../🚦️trampoline/🟦️.ts who promotes, ../📍️establish/🟦️.ts where the pin comes from, ../🟦️.ts the policy and the store */
async function executeImplementationOnceV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{
 requireIssuedScriptInvocationV1(original);requireIssuedResourceControlInvocationV1(control,original);
 environment=scopedPinEnvironmentV1(environment);
 const store=partitionRootOfV1(workspace,environment),resolution=holdInheritedPartitionPinV1(store,environment,resolvePartitionPinV1(environment,partitionPinPortsV1(store)));
 if("refusal"in resolution)throw Error(sealedTextV1(sealedLanguagesV1(environment),resolution.refusal));
 try{await runPinnedImplementationV1(store,entry,args,original,control,pinnedCommandEnvironmentV1(environment,resolution,store),resolution.group);}finally{if(resolution.lease)releasePartitionPinV1(store,resolution.lease);}
}
/** 🚀️ Starts the command from the exact snapshot and loader its pinned group holds for the entry; a group without them, or one another door pinned, is refused in both languages. */
async function runPinnedImplementationV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>,group:NonNullable<ReturnType<typeof readPartitionPinV1>>):Promise<void>{
 const languages=sealedLanguagesV1(environment),store=sealedEntryOfV1(workspace,entry),pointer=group.kernels.find(value=>value.entry===entry),text=pointer&&readSealedSnapshotV1(store,pointer),loader=pointer&&readSealedLoaderV1(store,pointer);
 if(!pointer)throw Error(sealedTextV1(languages,"partitionKernelMissing",{entry}));
 if(text===undefined||loader===undefined)throw Error(sealedTextV1(languages,"partitionIncomplete",{entry}));
 if(group.door.digest!==environment.SEMIO_SEALED_DOOR_DIGEST)throw Error(sealedTextV1(languages,"pinDisagrees"));
 profileMarkV1("source.served","sealed:"+pointer.digest.slice(0,12));
 const argv=[...prepareRepoCpuProfileArgumentsV1(environment),...capturedLoaderArgumentsV1(loader,[pointer.digest,...args],store.directory)];
 if(Buffer.byteLength(text)>closureSchema.definitions.Policy.const.maximumSnapshotBytes||!capturedCommandLineFitsV1(process.execPath,argv,sealedPolicyV1.maximumCommandLineCharacters))throw Error(sealedTextV1(languages,"commandPublicationBounded"));
 requireIssuedResourceControlInvocationV1(control,original);
 const childEnvironment={...implementationProcessEnvironmentV1(args,scriptResourceProcessEnvironmentV1(control,childPinEnvironmentV1(args,environment)),environment),[contentStoreSchemaV1.definitions.Policy.const.contentsEnvironment]:store.store},caller=original.capabilities as {workspaceRoot?:unknown;codeRoot?:unknown};
 const held=typeof caller.codeRoot==="string"&&caller.codeRoot!==caller.workspaceRoot?await(await import("../../⌨️command/📥️entry/🤝️runtime-exec/📤️holder/🟦️.ts")).withHeldExecKernelV1(original,control,argv,childEnvironment,text):false;
 if(!held)await withIssuedResourceOperationV1(control,()=>withRecapturedSnapshotV1(tap=>runOwnedCommand(process.execPath,argv,process.cwd(),"repository:command",scriptInvocationBudget(original,0),{control,signal:control.signal,env:childEnvironment,auxiliaryInput:{version:1,text},outputStyle:"stream-without-prefixes",onProgress:line=>{tap(line);return writeOwnedCommandOutputV1(process.stderr,line+"\n",control);}}),line=>writeOwnedCommandOutputV1(process.stderr,line,control),undefined,environment));
 requireIssuedResourceControlInvocationV1(control,original);
}

/** 🌱️ Yields dependency publication to the existing external restart boundary after this Original and its phase retire. */
export async function executeImplementationV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{await withDependencyReadmissionV1(()=>executeImplementationOnceV1(workspace,entry,args,original,control,environment));}
