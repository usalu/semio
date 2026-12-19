import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { createNxAuthorizerReadSessionV1, NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1 } from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import { partitionGroupV1, partitionGroupDigestV1, partitionUnusableV1, pinPartitionCandidateV1, releasePartitionPinV1 } from "../../🔀️partition/📌️retention/🟦️.ts";
import { sealedEntryOfV1, type SealedPolicyV1, type SealedPointerV1 } from "../../🟦️.ts";
import { discardStagedSealedV1 } from "../../📤️promotion/🟦️.ts";
import { promoteLiveTreeV1 } from "../../🔁️promoter/🟦️.ts";
import { runCandidateDoorV1 } from "../../✅️verification/🏃️promote/🟦️.ts";
import { runDependencyRecoveryV1 } from "../🟦️.ts";

/** 🧺️ The scratch base of a private Rust recovery: only the machine scratch the environment declares explicitly (an absolute `SEMIO_MACHINE_STATE_DIRECTORY`) with `/f/tmp` below it, never a guess; undefined when none is declared.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟨️.mjs the machine state directory */
export function privateRustRecoveryBaseV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{const state=environment.SEMIO_MACHINE_STATE_DIRECTORY;return state!==undefined&&state.startsWith("/")?state+"/f/tmp":undefined;}

/** 🪴️ Captures and runs only the private dependency-recovery pair; shared pointers never move. */
export async function runOwnedDependencyRecoveryV1(root:string,door:string,kernel:string,argv:readonly string[],environment:NodeJS.ProcessEnv,policy:SealedPolicyV1):Promise<number>{
 const base=join(root,".cache","f","tmp");mkdirSync(base,{recursive:true});const privateRoot=mkdtempSync(join(base,"dependency-recovery-")),generation=createNxAuthorizerReadSessionV1(NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1);let released=true;
 try {
  return await runDependencyRecoveryV1<SealedPointerV1,{token:string;digest:string}>(door,kernel,{
   async stage(entry){const result=await promoteLiveTreeV1(root,entry,environment,text=>process.stderr.write(text),undefined,{stage:true,generation,isolatedStore:privateRoot,workspaceSources:true});if(generation.exhausted()){if(result.status==="staged")discardStagedSealedV1(sealedEntryOfV1(privateRoot,entry,policy),result);throw Error("Authorizer generation byte budget exhausted");}if(result.status!=="staged")process.stderr.write("Dependency recovery staging refused: "+entry+" ("+result.status+")\n");return result;},
   pin(first,second){if(generation.exhausted())return;generation.files.clear();generation.listings.clear();generation.kinds.clear();const group=partitionGroupV1(first,[second]),token=pinPartitionCandidateV1(privateRoot,group,policy);if(token===undefined){process.stderr.write("Dependency recovery candidate pin refused: "+JSON.stringify(partitionUnusableV1(privateRoot,group,policy))+"\n");return;}released=false;return{token,digest:partitionGroupDigestV1(group)};},
   async run(pointer,pin){const result=await runCandidateDoorV1(root,argv,environment,policy,{store:sealedEntryOfV1(privateRoot,door,policy),pointer,pin:pin.token,pinned:pin.digest,pinRoot:privateRoot});if(typeof result==="number")return result;process.stderr.write("Dependency recovery candidate did not start: "+JSON.stringify(result)+"\n");return 1;},
   release(pin){released=releasePartitionPinV1(privateRoot,pin.token,policy);return released;},
   discard(entry,value){discardStagedSealedV1(sealedEntryOfV1(privateRoot,entry,policy),value as never);},
  });
 } finally { generation.files.clear();generation.listings.clear();generation.kinds.clear();if(released)rmSync(privateRoot,{recursive:true,force:true}); }
}
