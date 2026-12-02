import {randomBytes} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 🫀️ Whether a process of this machine is alive (a process we may not signal still is). */
export const snapshotAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

const ownerOf=(lock:string):number=>{try{return Number(readFileSync(join(lock,"owner"),"utf8"));}catch{return NaN;}};
const unique=(pid:number):string=>`${pid}.${randomBytes(4).toString("hex")}`;

/** 🔎️ The live process that holds the lease `name` below `base`, nothing when it is free or its owner is dead.
 * @see snapshotLeaseTakeV1 */
export function snapshotLeaseOwnerV1(base:string,name:string,suffix:string):number|undefined{
 const owner=ownerOf(join(base,name+suffix));
 return Number.isInteger(owner)&&snapshotAliveV1(owner)?owner:undefined;
}

/** 📌️ Takes the lease `name` below `base` for `pid` and returns its release, nothing when another live process holds it. The lease is a folder that appears whole in one rename (the owner file is inside before the folder has its name), so no reader ever sees a lease without an owner and none can mistake a lease in the making for a dead one; a lease of a dead process is moved away in one rename that only one taker wins (and given back when the winner finds it was not the stale one it read), so a lease is held by exactly one live process. `reentrant` lets the same process take its own lease again. The release removes the lease only while it still names `pid`.
 * @see snapshotLeaseOwnerV1 */
export function snapshotLeaseTakeV1(base:string,name:string,suffix:string,pid:number=process.pid,reentrant:boolean=true):(()=>void)|undefined{
 mkdirSync(base,{recursive:true});
 const lock=join(base,name+suffix);
 for(let round=0;round<3;round++){
  const staging=join(base,`.${name}.${unique(pid)}.new`);
  mkdirSync(staging);writeFileSync(join(staging,"owner"),String(pid));
  try{renameSync(staging,lock);return ()=>{if(ownerOf(lock)===pid)rmSync(lock,{recursive:true,force:true});};}catch{rmSync(staging,{recursive:true,force:true});}
  const owner=ownerOf(lock);
  if(Number.isInteger(owner)&&snapshotAliveV1(owner)&&(owner!==pid||!reentrant))return undefined;
  const grave=join(base,`.${name}.${unique(pid)}.dead`);
  try{renameSync(lock,grave);}catch{continue;}
  if(ownerOf(grave)!==owner&&Number.isInteger(ownerOf(grave))&&snapshotAliveV1(ownerOf(grave))){try{renameSync(grave,lock);}catch{rmSync(grave,{recursive:true,force:true});}return undefined;}
  rmSync(grave,{recursive:true,force:true});
 }
 return undefined;
}

/** 🛡️ Runs `work` while this process holds the lease `name` (the one it already holds, or a new one released afterwards) and refuses with `snapshot-lane-busy` when another live process holds it: whatever rewrites a lane in place goes through here, so a lane in use is never removed, recycled or rewritten by a second command.
 * @see snapshotLeaseTakeV1 */
export async function snapshotLeaseGuardV1<T>(base:string,name:string,suffix:string,work:()=>Promise<T>,pid:number=process.pid):Promise<T>{
 if(snapshotLeaseOwnerV1(base,name,suffix)===pid)return work();
 const release=snapshotLeaseTakeV1(base,name,suffix,pid);
 if(release===undefined)throw Error("snapshot-lane-busy: "+name);
 try{return await work();}finally{release();}
}

/** 🧹️ Removes what a crashed taker left in `base`: staging and moved-away leases older than `maximumAgeMs`. */
export function snapshotLeaseSweepV1(base:string,nowMs:number,maximumAgeMs:number=3600_000):void{
 let names:string[];try{names=readdirSync(base);}catch{return;}
 for(const name of names)if(name.startsWith(".")&&(name.endsWith(".new")||name.endsWith(".dead"))){const at=statSync(join(base,name),{throwIfNoEntry:false})?.mtimeMs;if(at!==undefined&&nowMs-at>maximumAgeMs)rmSync(join(base,name),{recursive:true,force:true});}
}
