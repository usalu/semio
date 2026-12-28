import {isAbsolute} from "node:path";
import {pinOwnerTokenV1,pinScopePolicyV1} from "../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {repinPartitionGroupV1,releasePartitionPinV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";

/** 🔏️ Resolves the detached host's retained implementation into its own scoped pin. */
export async function withHostSealV1(root:string,environment:NodeJS.ProcessEnv,run:(environment:NodeJS.ProcessEnv)=>Promise<void>,ports={repin:repinPartitionGroupV1,release:releasePartitionPinV1}):Promise<void>{
 const seal=environment.SEMIO_HOST_SEAL;
 if(seal===undefined){await run(environment);return;}
 const store=environment.SEMIO_HOST_SEAL_ROOT;
 if(store!==undefined&&!isAbsolute(store))throw new Error("Absolute host seal root required");
 root=store??root;
 let held:ReturnType<typeof repinPartitionGroupV1>;
 try{if(/^[a-f0-9]{64}$/u.test(seal))held=ports.repin(root,seal);}catch(cause){
  const code=cause&&typeof cause==="object"&&"code" in cause?cause.code:undefined,known=typeof code==="string"&&["SQLITE_BUSY","SQLITE_LOCKED","SQLITE_CORRUPT","SQLITE_CANTOPEN","SQLITE_IOERR","EACCES","EPERM","ENOENT","EMFILE","ENFILE","ENOSPC","EIO"].includes(code)?code:"unknown";
  throw new Error("Host seal repin failed ("+known+", group "+seal+") / Host-Siegel-Pin fehlgeschlagen ("+known+", Gruppe "+seal+")",{cause});
 }
 if(!held)throw new Error("The requested host seal is no longer retained / Das angeforderte Host-Siegel ist nicht mehr vorhanden");
 const next={...environment,SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:seal,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,[pinScopePolicyV1.owner]:pinOwnerTokenV1()};
 delete next.SEMIO_HOST_SEAL; delete next.SEMIO_HOST_SEAL_ROOT;
 try{await run(next);}finally{ports.release(root,held.token);}
}
