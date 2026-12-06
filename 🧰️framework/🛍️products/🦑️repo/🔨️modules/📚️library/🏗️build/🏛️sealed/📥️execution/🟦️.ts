import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{prepareRepoCpuProfileArgumentsV1}from"../../⏱️profile/📊️cpu/🟨️.mjs";
import{withDependencyReadmissionV1}from"../../📥️source/🔏️closure/🔁️dependencies/🟦️.ts";
import{answerLiveCurrentGraphQueryV1}from"../../📥️source/🔏️closure/🚪️command/🌱️live/🟦️.ts";
import{executeCapturedBuildSourceV1}from"../../📥️source/🔏️closure/🚪️command/🏃️execute/🟦️.ts";
import closureSchema from"../../📥️source/🔏️closure/🧬️schema/🔣️.json"with{type:"json"};
import{profileMarkV1}from"../../⏱️profile/🟨️.mjs";
import{runOwnedCommand,writeOwnedCommandOutputV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,requireIssuedScriptInvocationV1,scriptResourceProcessEnvironmentV1,scriptInvocationBudget,withIssuedResourceOperationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{relative}from"node:path";
import{fileURLToPath}from"node:url";
import{implementationModeV1,readSealedLoaderV1,readSealedPointerV1,readSealedReceiptV1,readSealedSnapshotV1,sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1}from"../🟦️.ts";
import{readPartitionPinV1}from"../🔀️partition/📌️retention/🟦️.ts";
export{implementationProcessEnvironmentV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{implementationProcessEnvironmentV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";

/** 🚦️ Runs one command of the build tool from the implementation its mode selects: `live` captures the live tree for this command exactly as before (the opt-in of the agent that edits the tool), anything else runs the stored snapshot the front-door trampoline promoted (the same snapshot, digest and loader the front door itself runs from). A store without a readable snapshot says so in both languages and runs the live tree, so the sealed layer is never the reason a command does not run.
 * @see ../🚦️trampoline/🟦️.ts who promotes, ../🟦️.ts the policy and the store */
async function executeImplementationOnceV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{
 requireIssuedScriptInvocationV1(original);requireIssuedResourceControlInvocationV1(control,original);
 if(implementationModeV1(environment)==="live"){const live=await answerLiveCurrentGraphQueryV1(workspace,entry,args,original,control,environment);return live.answered?undefined:executeCapturedBuildSourceV1(workspace,entry,args,original,control,environment,live.catalogueData);}
 const pin=environment.SEMIO_SEALED_PARTITION_PIN,group=pin?readPartitionPinV1(workspace,pin):undefined,store=sealedEntryOfV1(workspace,entry),pointer=group?.kernels.find(value=>value.entry===entry),text=pointer&&readSealedSnapshotV1(store,pointer),loader=pointer&&readSealedLoaderV1(store,pointer);
 if(!pointer||text===undefined||loader===undefined)throw Error("Authenticated command partition is unavailable");
 if(!group||group.door.digest!==environment.SEMIO_SEALED_DOOR_DIGEST)throw Error("Authenticated door and command pin disagree");
 profileMarkV1("source.served","sealed:"+pointer.digest.slice(0,12));
 const argv=[...prepareRepoCpuProfileArgumentsV1(environment),...capturedLoaderArgumentsV1(loader,[pointer.digest,...args])];
 if(Buffer.byteLength(text)>closureSchema.definitions.Policy.const.maximumSnapshotBytes||!capturedCommandLineFitsV1(process.execPath,argv,sealedPolicyV1.maximumCommandLineCharacters))throw Error(sealedTextV1(sealedLanguagesV1(environment),"commandPublicationBounded"));
 requireIssuedResourceControlInvocationV1(control,original);
 await withIssuedResourceOperationV1(control,()=>runOwnedCommand(process.execPath,argv,process.cwd(),"repository:command",scriptInvocationBudget(original,0),{control,signal:control.signal,env:implementationProcessEnvironmentV1(args,scriptResourceProcessEnvironmentV1(control,environment),environment),auxiliaryInput:{version:1,text},outputStyle:"stream-without-prefixes",onProgress:line=>writeOwnedCommandOutputV1(process.stderr,line+"\n",control)}));
 requireIssuedResourceControlInvocationV1(control,original);
}

/** 🌱️ Yields dependency publication to the existing external restart boundary after this Original and its phase retire. */
export async function executeImplementationV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{await withDependencyReadmissionV1(()=>executeImplementationOnceV1(workspace,entry,args,original,control,environment));}
