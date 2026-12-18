import {pinOwnerTokenV1,pinScopePolicyV1} from "../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {repinPartitionGroupV1,releasePartitionPinV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";

/** 🔏️ Resolves the detached host's retained implementation into its own scoped pin. */
export async function withHostSealV1(root:string,environment:NodeJS.ProcessEnv,run:(environment:NodeJS.ProcessEnv)=>Promise<void>,ports={repin:repinPartitionGroupV1,release:releasePartitionPinV1}):Promise<void>{
 const seal=environment.SEMIO_HOST_SEAL;
 if(seal===undefined){await run(environment);return;}
 let held:ReturnType<typeof repinPartitionGroupV1>;
 try{if(/^[a-f0-9]{64}$/u.test(seal))held=ports.repin(root,seal);}catch{}
 if(!held)throw new Error("The requested host seal is no longer retained / Das angeforderte Host-Siegel ist nicht mehr vorhanden");
 const next={...environment,SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:seal,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,[pinScopePolicyV1.owner]:pinOwnerTokenV1()};
 delete next.SEMIO_HOST_SEAL;
 try{await run(next);}finally{ports.release(root,held.token);}
}
