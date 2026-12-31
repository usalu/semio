import {closeSync,constants,lstatSync,mkdirSync,openSync} from "node:fs";
import {dirname} from "node:path";
import {physicalLockBackendV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

const SUFFIX=".lock",RETRY_MILLISECONDS=20;
export type Interrupt={cancelled?():boolean};
export class StoreError extends Error{
 declare readonly code:"duplicate"|"corrupt"|"too-large"|"cancelled"|"invalid"|"io";
 constructor(code:StoreError["code"],message:string){super(message);this.code=code;this.name="StoreError";}
}

const exists=(path:string):boolean=>{try{lstatSync(path);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}};
const pause=(milliseconds:number):void=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};
export const checkInterrupt=(interrupt?:Interrupt):void=>{if(interrupt?.cancelled?.()===true)throw new StoreError("cancelled","cancelled");};

function verifyHistoryPath(path:string):void{
 let facts;
 try{facts=lstatSync(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}
 if(!facts.isFile()||facts.nlink!==1)throw new StoreError("io","Original physical event log file required");
}

/** 🔒️ Serializes event-log histories across append, recovery and replay with the kernel lock of the `<log>.lock` sidecar, the same file and lock the Rust store takes (flock on macOS and Linux, `LockFileEx` on Windows), so a Rust and a TypeScript writer on one machine exclude each other; `undefined` when nothing exists yet and creation is not allowed. The caller releases through `release`.
 * @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/🗄️store/🔒️ownership/🦀️.rs */
export function acquire(log:string,allowCreation:boolean,interrupt?:Interrupt):{release():void}|undefined{
 checkInterrupt(interrupt);
 const sidecar=log+SUFFIX,stage=log+".stage",next=stage+".next";
 if(!allowCreation&&![log,stage,next,sidecar].some(exists))return undefined;
 if(allowCreation)mkdirSync(dirname(sidecar),{recursive:true});
 checkInterrupt(interrupt);
 closeSync(openSync(sidecar,constants.O_CREAT|constants.O_RDWR|(constants.O_NOFOLLOW??0),0o600));
 const backend=physicalLockBackendV1();
 try{
  backend.retain(sidecar);
  while(!backend.tryLock("exclusive")){checkInterrupt(interrupt);pause(RETRY_MILLISECONDS);}
  checkInterrupt(interrupt);
  [log,stage,next].forEach(verifyHistoryPath);
 }catch(error){backend.close();throw error;}
 return {release:()=>backend.close()};
}
