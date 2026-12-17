import {randomBytes} from "node:crypto";
import {lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,type BigIntStats} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {acquireResourceLease,ResourceLeaseTimeoutErrorV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";

import {processIdentityForPidV1,processPidExistsV1,processRecordAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🫀️ Whether a process of this machine is alive (a process we may not signal still is). */
export function snapshotAliveV1(pid:number):boolean{return Number.isSafeInteger(pid)&&pid>0&&processPidExistsV1(pid);}

const holderAlive=(pid:number,startMs:number|undefined):boolean=>snapshotAliveV1(pid)&&processRecordAliveV1(pid,startMs);
const ownerOf=(lock:string):number=>{try{return Number(readFileSync(join(lock,"owner"),"utf8"));}catch{return NaN;}};
const startedAtOf=(lock:string):number|undefined=>{try{return Number(readFileSync(join(lock,"started-at"),"utf8"));}catch{return undefined;}};
const generationOf=(lock:string):string|undefined=>{try{return readFileSync(join(lock,"generation"),"utf8");}catch{return undefined;}};
const unique=(pid:number):string=>`${pid}.${randomBytes(8).toString("hex")}`;
const ownerFiles=["owner","started-at","generation"] as const;
const identityOf=(path:string)=>lstatSync(path,{bigint:true,throwIfNoEntry:false});
const sameIdentity=(left:BigIntStats,right:BigIntStats|undefined)=>right?.dev===left.dev&&right.ino===left.ino;
type LocalLease=Readonly<{pid:number;start:number;generation:string;directory:BigIntStats;members:readonly BigIntStats[];releaseCustody:()=>void}>&{holders:number};
const localLeases=new Map<string,LocalLease>();
const directoryMatches=(lock:string,lease:LocalLease)=>{
 const physical=identityOf(lock);
 return !!physical?.isDirectory()&&sameIdentity(lease.directory,physical);
};
const membersMatch=(lock:string,lease:LocalLease)=>ownerFiles.every((name,index)=>{
 const physical=identityOf(join(lock,name)),held=lease.members[index]!;
 return !!physical?.isFile()&&physical.nlink===1n&&sameIdentity(held,physical)&&physical.ctimeNs===held.ctimeNs
  &&physical.mtimeNs===held.mtimeNs&&physical.size===held.size;
});
const leaseProofs=new WeakMap<()=>void,{lock:string;lease:LocalLease;start:number;live:boolean}>();

/** 🔐️ Requires the exact unreleased private lane lease, not an observed PID or copied release. */
export function snapshotRequireLeaseV1(release:()=>void,base:string,name:string,suffix:string){
 const proof=leaseProofs.get(release);
 if(!proof?.live||proof.lock!==resolve(base,name+suffix)||localLeases.get(proof.lock)!==proof.lease||!directoryMatches(proof.lock,proof.lease)||!membersMatch(proof.lock,proof.lease)||ownerOf(proof.lock)!==proof.lease.pid||generationOf(proof.lock)!==proof.lease.generation||startedAtOf(proof.lock)!==proof.start||!processRecordAliveV1(proof.lease.pid,proof.start))throw refuseBuildV1("invalid","snapshot.actual-held-snapshot-lease-required");
 return Object.freeze({pid:proof.lease.pid,startMs:proof.start,generation:proof.lease.generation});
}

/** 🔐️ Serializes lane admission and base retirement through crash-recoverable external custody. */
export async function withSnapshotLeaseMutationV1<T>(base:string,work:()=>T|Promise<T>):Promise<T>{
 const lease=await acquireResourceLease({directory:join(dirname(dirname(resolve(base))),".snapshot-leases"),resource:"base:"+resolve(base),mode:"exclusive",signal:AbortSignal.timeout(30_000),timeoutMs:30_000});
 try{return await work();}finally{lease.release();}
}

function releaseOf(lock:string,lease:LocalLease):()=>void{
 lease.holders++;
 let released=false;
 const proof={lock,lease,start:lease.start,live:true};
 const release=()=>{
  if(released)return;
  released=true;proof.live=false;
  if(--lease.holders!==0)return;
  if(localLeases.get(lock)===lease)localLeases.delete(lock);
  try{if(directoryMatches(lock,lease)&&membersMatch(lock,lease)&&ownerOf(lock)===lease.pid&&generationOf(lock)===lease.generation)rmSync(lock,{recursive:true,force:true});}finally{lease.releaseCustody();}
 };
 leaseProofs.set(release,proof);return release;
}

/** 🔎️ The live process that holds the lease `name` below `base`, nothing when it is free or its recorded process no longer holds the PID.
 * @see snapshotLeaseTakeV1 */
export function snapshotLeaseOwnerV1(base:string,name:string,suffix:string):number|undefined{
 const lock=join(base,name+suffix),owner=ownerOf(lock);
 return holderAlive(owner,startedAtOf(lock))?owner:undefined;
}

/** 📌️ Publishes one owner and generation together. Reentrant holders share a generation until all their releases have completed.
 * @see snapshotLeaseOwnerV1 */
export async function snapshotLeaseTakeV1(base:string,name:string,suffix:string,pid:number=process.pid,reentrant:boolean=true):Promise<(()=>void)|undefined>{
 return withSnapshotLeaseMutationV1(base,async()=>{
  if(!snapshotAliveV1(pid))return undefined;
  mkdirSync(base,{recursive:true});
  const lock=resolve(base,name+suffix),local=localLeases.get(lock);
  if(local?.pid===pid&&directoryMatches(lock,local)&&membersMatch(lock,local)&&ownerOf(lock)===pid&&generationOf(lock)===local.generation)return reentrant?releaseOf(lock,local):undefined;
  let custody:Awaited<ReturnType<typeof acquireResourceLease>>;
  try{custody=await acquireResourceLease({directory:join(dirname(dirname(resolve(base))),".snapshot-leases"),resource:"lane:"+lock,mode:"exclusive",signal:new AbortController().signal,timeoutMs:0});}
  catch(error){if(error instanceof ResourceLeaseTimeoutErrorV1)return undefined;throw error;}
  let handedOff=false;
  try{
   for(let round=0;round<3;round++){
    const generation=unique(pid),start=processIdentityForPidV1(pid).startMs,staging=join(base,"."+name+"."+generation+".new");
    mkdirSync(staging);
    writeFileSync(join(staging,"owner"),String(pid));
    writeFileSync(join(staging,"generation"),generation);
    writeFileSync(join(staging,"started-at"),String(start));
    try{
     const directory=identityOf(staging)!,members=ownerFiles.map(file=>identityOf(join(staging,file))!);
     renameSync(staging,lock);
     const lease={pid,start,generation,directory,members,holders:0,releaseCustody:()=>custody.release()};
     localLeases.set(lock,lease);handedOff=true;
     return releaseOf(lock,lease);
    }catch{rmSync(staging,{recursive:true,force:true});}
    const owner=ownerOf(lock),startMs=startedAtOf(lock);
    if(holderAlive(owner,startMs))return owner===pid&&reentrant?()=>{}:undefined;
    const grave=join(base,"."+name+"."+unique(pid)+".dead");
    try{renameSync(lock,grave);}catch{continue;}
    rmSync(grave,{recursive:true,force:true});
   }
   return undefined;
  }finally{if(!handedOff)custody.release();}
 });
}

/** 🛡️ Keeps the lane held for the duration of `work`, including work that borrows a locally held generation.
 * @see snapshotLeaseTakeV1 */
export async function snapshotLeaseGuardV1<T>(base:string,name:string,suffix:string,work:()=>Promise<T>,pid:number=process.pid):Promise<T>{
 const release=await snapshotLeaseTakeV1(base,name,suffix,pid);
 if(release===undefined)throw Error("snapshot-lane-busy: "+name);
 try{return await work();}finally{release();}
}

/** 🧹️ Removes what a crashed taker left in `base`: staging and moved-away leases older than `maximumAgeMs`. */
export function snapshotLeaseSweepV1(base:string,nowMs:number,maximumAgeMs:number=3600_000):void{
 let names:string[];try{names=readdirSync(base);}catch{return;}
 for(const name of names)if(name.startsWith(".")&&(name.endsWith(".new")||name.endsWith(".dead"))){const at=statSync(join(base,name),{throwIfNoEntry:false})?.mtimeMs;if(at!==undefined&&nowMs-at>maximumAgeMs)rmSync(join(base,name),{recursive:true,force:true});}
}
