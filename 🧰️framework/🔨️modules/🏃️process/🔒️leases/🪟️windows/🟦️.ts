import {readFileSync,renameSync,unlinkSync} from "node:fs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {sleepUnlessAborted} from "../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

const policy=schema.definitions.Policy.const;

/** 🪟️ The file operations the lease store performs on its own files, as ports: a test (or a host with other rules) replaces one, the platform decides which errors are only busy. */
export type LeaseFilePortsV1=Readonly<{platform:string;unlink(path:string):void;rename(from:string,to:string):void;sleep(milliseconds:number,signal?:AbortSignal):Promise<void>}>;

/** 🏠️ The real operations of this host. */
export const leaseFilePortsV1:LeaseFilePortsV1=Object.freeze({
 platform:process.platform,
 unlink:path=>unlinkSync(path),
 rename:(from,to)=>renameSync(from,to),
 sleep:async(milliseconds,signal)=>{await sleepUnlessAborted(milliseconds,signal);signal?.throwIfAborted();},
});

/** 🚧️ Whether a file error is only a sharing violation: on Windows `EBUSY`, `EPERM` and `EACCES` while another process holds the file open, never on POSIX hosts (there the same codes are real refusals). Mirrors the `busy` kind of the churn race table. See https://learn.microsoft.com/windows/win32/fileio/sharing-and-locking */
export function leaseFileBusyV1(error:unknown,platform:string=process.platform):boolean{
 const code=(error as {code?:unknown}|null)?.code,codes=(policy.busyCodes as Readonly<Record<string,readonly string[]>>)[platform];
 return typeof code==="string"&&codes!==undefined&&codes.includes(code);
}

/** 🗄️ Whether SQLite failed to open a lease file only transiently: on Windows `SQLITE_CANTOPEN` (primary result 14) while the file is delete-pending or still held by a scanner after SQLite's own retries; elsewhere it is a real refusal. See https://www.sqlite.org/rescode.html#cantopen */
export function leaseDatabaseUnopenableBusyV1(error:unknown,platform:string=process.platform):boolean{
 const rule=(policy.unopenable as Readonly<Record<string,{code:string;primary:number}>>)[platform],value=error!==null&&typeof error==="object"?error as{code?:string;errcode?:number;errno?:number}:undefined;
 return rule!==undefined&&(value?.code===rule.code||((value?.errcode??value?.errno??-1)&255)===rule.primary);
}

/** 🔁️ Whether SQLite reports the database file replaced or moved under an open connection (`SQLITE_IOERR_VNODE`, extended result 6922, raised by macOS when a file's vnode changes); the connection is dead and only a close and reopen recovers. See https://www.sqlite.org/rescode.html#ioerr_vnode */
export function leaseDatabaseReplacedV1(error:unknown):boolean{
 const rule=policy.replaced,value=error!==null&&typeof error==="object"?error as{code?:string;errcode?:number;errno?:number}:undefined;
 return value?.code===rule.code||(value?.errcode??value?.errno)===rule.extended;
}

/** 🔂️ Whether a failed acquisition may close its connection and acquire again: the file was replaced under it, or a file-lock call failed with an operating-system error SQLite does not map to busy (`SQLITE_IOERR_LOCK`, extended result 3850). Only for a connection that has issued no lease: closing it drops every lock it took. See https://www.sqlite.org/rescode.html#ioerr_lock */
export function leaseDatabaseReacquirableV1(error:unknown):boolean{
 const rule=policy.lockFault,value=error!==null&&typeof error==="object"?error as{code?:string;errcode?:number;errno?:number}:undefined;
 return leaseDatabaseReplacedV1(error)||value?.code===rule.code||(value?.errcode??value?.errno)===rule.extended;
}

/** ⏱️ The pauses before a transiently unopenable lease database is given up on, in milliseconds. */
export const leaseUnopenablePausesV1:readonly number[]=Object.freeze([...policy.pausesMilliseconds]);

/** 🗑️ The `rmSync` options that survive a transient sharing violation on this platform (Node's own bounded retry), `force` everywhere. */
export function leaseRemovalOptionsV1(platform:string=process.platform):Readonly<{force:true;maxRetries?:number;retryDelay?:number}>{
 const rule=(policy.removal as Readonly<Record<string,{maxRetries:number;retryDelay:number}>>)[platform];
 return rule===undefined?{force:true}:{force:true,...rule};
}

/** 🔁️ The verdict of {@link settleLeaseFileV1}: the value, or the busy error that stayed through every pause. */
export type LeaseFileSettleV1<T>=Readonly<{settled:true;value:T}>|Readonly<{settled:false;error:unknown}>;

/** 🔂️ Runs one lease file operation: a sharing violation is retried on the declared pauses (cancellable), a persistent one comes back as `settled:false` so the caller can keep the file for the next sweep, and any other error is thrown at once. */
export async function settleLeaseFileV1<T>(operation:()=>T,ports:Pick<LeaseFilePortsV1,"platform"|"sleep">=leaseFilePortsV1,signal?:AbortSignal):Promise<LeaseFileSettleV1<T>>{
 for(let attempt=0;;attempt++){
  try{return{settled:true,value:operation()};}
  catch(error){
   if(!leaseFileBusyV1(error,ports.platform))throw error;
   const pause=policy.pausesMilliseconds[attempt];if(pause===undefined)return{settled:false,error};
   await ports.sleep(pause,signal);
  }
 }
}

/** 📜️ Reads one exact queue ticket through bounded sharing races; a persistent refusal never becomes an absent predecessor. */
export type LeaseQueueReadPortsV1=Pick<LeaseFilePortsV1,"platform"|"sleep">&Readonly<{read(path:string):string}>;
const leaseQueueReadPortsV1:LeaseQueueReadPortsV1=Object.freeze({...leaseFilePortsV1,read:(path:string)=>readFileSync(path,"utf8")});

/** 🔒️ Retains the same signal and caller check around each physical read; only released names count as absent. */
export async function readLeaseQueueTicketV1(path:string,signal:AbortSignal,check:()=>void,ports:LeaseQueueReadPortsV1=leaseQueueReadPortsV1):Promise<string|undefined>{
 for(let attempt=0;;attempt++){
  signal.throwIfAborted();check();let value:string;
  try{value=ports.read(path);}
  catch(error){
   signal.throwIfAborted();check();const code=(error as NodeJS.ErrnoException|null|undefined)?.code;
   if(code==="ENOENT")return undefined;
   if(code!=="EINTR"&&!leaseFileBusyV1(error,ports.platform))throw error;
   const pause=policy.pausesMilliseconds[attempt];if(pause===undefined)throw error;
   await ports.sleep(pause,signal);continue;
  }
  signal.throwIfAborted();check();return value;
 }
}
