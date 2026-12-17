import {resolve} from "node:path";
import {preparePersistentPhysicalLockV1,type PhysicalLockBackendV1,type PhysicalLockModeV1} from "../../📁️physical/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type PhysicalGateRoleV1="reader"|"writer";
export interface PhysicalGateV1 {tryTake():boolean;check():void;close():void;}

/** 🚦️ Holds the turnstile while a writer drains existing readers; a refused reader must create a new attempt. Kernel lock admission does not promise fairness among turnstile waiters. */
export function preparePhysicalGateV1(turnstilePath:string,bodyPath:string,role:PhysicalGateRoleV1):PhysicalGateV1{
 if(resolve(turnstilePath)===resolve(bodyPath)||(role!=="reader"&&role!=="writer"))throw Error("Distinct physical gate paths and a valid role required");
 const policy=schema.definitions.Policy.const[role],turnstile=preparePersistentPhysicalLockV1(turnstilePath);let body:PhysicalLockBackendV1;
 try{body=preparePersistentPhysicalLockV1(bodyPath);}catch(error){turnstile.close();throw error;}
 let closed=false,turn=false,held=false;
 const close=()=>{if(closed)return;closed=true;try{body.close();}finally{turnstile.close();}};
 const check=()=>{if(closed||!held)throw Error("Physical gate is not held");body.verify();if(policy.retainTurnstile)turnstile.verify();};
 const tryTake=()=>{
  if(closed)throw Error("Physical gate is closed");
  try{
   if(held){check();return true;}
   if(!turn){if(!turnstile.tryLock(policy.turnstile as PhysicalLockModeV1))return false;turn=true;}
   turnstile.verify();
   if(!body.tryLock(policy.body as PhysicalLockModeV1)){if(!policy.retainTurnstile)close();return false;}
   body.verify();turnstile.verify();held=true;
   if(!policy.retainTurnstile)turnstile.close();
   return true;
  }catch(error){close();throw error;}
 };
 return Object.freeze({tryTake,check,close});
}
