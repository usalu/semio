import {OwnedCommandFailure} from "../../../../../🎛️owned-execution/📪️outcome/🟦️.ts";

/** 🔎️ Rechecks already observed Cargo recipe custody only after the actual graph child exits 101. */
export async function recheckCargoGraphFailureV1<T>(capture:()=>Promise<T>,recheck:()=>Promise<void>,check:()=>void):Promise<T>{
 try{return await capture();}catch(error){
  check();if(!(error instanceof OwnedCommandFailure)||error.label!=="cargo:planning-capture"||error.outcome.status!==101||error.outcome.signal!==null)throw error;
  try{await recheck();}catch(changed){check();throw changed;}check();throw error;
 }
}
