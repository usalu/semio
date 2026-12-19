import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import{createHash}from"node:crypto";
import{writeSync}from"node:fs";
import{buildSourceClosureStreamLoaderV1}from"../../📥️source/🔏️closure/🍞️bun/🚰️stream/🟦️.ts";
import type{CapturedBuildCommandProofV1}from"../../📥️source/🔏️closure/🚪️command/🟦️.ts";
import{sealedPolicyV1}from"../🟦️.ts";
import{sealedWorkspaceRootV1}from"../🏠️workspace/🟦️.ts";
import{watchOrphanV1}from"../🪦️orphan/🟦️.ts";
import{pinOwnerTokenV1,pinScopePolicyV1,scopedPinEnvironmentV1}from"../🪪️pin-scope/🟦️.ts";
import{adoptPartitionPinV1,partitionRootOfV1,partitionRootVariableV1,releasePartitionPinV1}from"../🔀️partition/📌️retention/🟦️.ts";
import{runDoorKernelV1}from"./🚀️kernel/🟦️.ts";
/** 🏷️ The first argument that starts the front door instead of a verb kernel. */
export const sealedDoorRoleV1="--semio-role=door";
const checkV1=(proof:CapturedBuildCommandProofV1)=>sealedPolicyV1.check.argument+proof.sha256;

/** 🧪️ Checks the authenticated door and its loader before promotion: the door holds nothing else than its launcher, so its load is the check of the module graph it runs. */
async function answerCheckV1(proof:CapturedBuildCommandProofV1):Promise<void>{
 const loaderSha256=createHash("sha256").update(buildSourceClosureStreamLoaderV1).digest("hex"),matches=loaderSha256===proof.loaderSha256;
 process.stdout.write(JSON.stringify({check:"loaded",matches,loaderSha256,...(matches?{}:{loader:buildSourceClosureStreamLoaderV1})})+"\n");
}
/** 🚪️ Runs the front door from the sealed snapshot: it reports its start, adopts the pin of its trampoline and enters the kernel the trampoline pinned for the command under the door role (`runDoorKernelV1`), so the closure of the door holds what every command needs at its start and none of the command families; the entry script of the next restart is the one the user started (named by the kernel role), so a restart starts the next snapshot from the store, and a door whose trampoline is gone stops itself (`watchOrphanV1`). */
async function runDoorV1(argv:readonly string[],proof:CapturedBuildCommandProofV1,ready:number):Promise<void>{
 if(scopedPinEnvironmentV1(process.env)!==process.env)for(const name of pinScopePolicyV1.scoped)delete process.env[name];
 const inherited=process.env.SEMIO_SEALED_PARTITION_PIN,store=partitionRootOfV1(proof.root,process.env),adopted=inherited?adoptPartitionPinV1(store,inherited):undefined;
 if(adopted){process.env.SEMIO_SEALED_PARTITION_PIN=adopted;process.env[partitionRootVariableV1]=store;process.env[pinScopePolicyV1.owner]=pinOwnerTokenV1();}
 try{writeSync(ready,"ready\n");}catch{}
 watchOrphanV1();
 process.env.SEMIO_SEALED_DOOR_DIGEST=proof.sha256;
 process.env[sealedPolicyV1.modeVariable]="sealed";
 try{process.exitCode=await runDoorKernelV1(sealedWorkspaceRootV1(proof.root,process.env),argv,process.env);}finally{if(adopted)releasePartitionPinV1(store,adopted);}
}
/** 🏛️ Runs the authenticated front door or its promotion check. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 if(args.length===1&&args[0]===checkV1(proof))return answerCheckV1(proof);
 if(args[0]===sealedDoorRoleV1)return runDoorV1(args.slice(1),proof,sealedPolicyV1.readyDescriptor);
 throw refuseBuildV1("failed","sealed.captured-door-requires-its-declared-role");
}
