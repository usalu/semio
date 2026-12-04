import {HostWardenCancelledErrorV1,readHostWardenCancelV1,retryAfterHostWardenCancelV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

/** 🔁️ Re-enters released registry custody only for the exact failed owned Cargo fetch. */
export async function withCargoFetchWardenRecoveryV1<T>(run:(capture:(error:unknown,pid:number|undefined,signal:string|null)=>void)=>Promise<T>,options:Readonly<{signal:AbortSignal;report:(line:string)=>void;read?:(pid:number,now:number)=>ReturnType<typeof readHostWardenCancelV1>;directory?:string}>):Promise<T>{
 let original:unknown;
 try{return await retryAfterHostWardenCancelV1(async(_attempt,started)=>{
  let failure:unknown,pid:number|undefined,signal:string|null=null;
  try{return await run((error,child,terminal)=>{failure=error;pid=child;signal=terminal;});}
  catch(error){options.signal.throwIfAborted();if(error!==failure||pid===undefined||(signal!=="SIGTERM"&&signal!=="SIGKILL"))throw error;const now=Date.now(),record=options.read?options.read(pid,now):readHostWardenCancelV1(pid,options.directory,now);if(record&&record.pid===pid&&record.atMs>=started&&record.atMs<=now){original=error;throw new HostWardenCancelledErrorV1([record]);}throw error;}
 },{signal:options.signal,report:options.report,directory:options.directory});}
 catch(error){if(error instanceof HostWardenCancelledErrorV1&&original!==undefined){error.message+="\nOriginal Cargo fetch failure: "+(original instanceof Error?original.message:String(original));Object.defineProperty(error,"cause",{value:original});}options.signal.throwIfAborted();throw error;}
}

/** 📴️ Adds the offline explanation only to the same unresolved fetch failure. */
export function offlineCargoFetchFailureV1(error:unknown,original:unknown,offline:boolean):unknown{
 if(!offline||original===undefined||error!==original&&(!(error instanceof HostWardenCancelledErrorV1)||error.cause!==original))return error;
 const prefix="Original offline Cargo dependency acquisition refused: ";
 if(error instanceof HostWardenCancelledErrorV1){error.message=prefix+error.message;return error;}
 return new Error(prefix+(error instanceof Error?error.message:String(error)),{cause:error});
}
