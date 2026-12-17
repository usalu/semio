import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {fleetWorkerDiskV1} from "../../../../../🚢️fleet-status/💽️worker-disk/🟦️.ts";
import type {RemoteCandidateV1} from "../../🔌️client/🟦️.ts";

const MEGABYTE=1024*1024,STALE_SECONDS=3600;

/** 💽️ The free disk of every worker that published a fresh `partitions.json` into the fleet store, in megabytes per origin; a worker whose record is missing, malformed or older than an hour is absent (unknown, never zero). */
export function readFleetFreeDiskV1(storeRoot:string,nowMs:number):ReadonlyMap<string,number>{
 const out=new Map<string,number>(),directory=join(storeRoot,"v1","origins");
 let origins:string[];
 try{origins=readdirSync(directory).sort();}catch{return out;}
 for(const origin of origins)try{
  const disk=fleetWorkerDiskV1(JSON.parse(readFileSync(join(directory,origin,"partitions.json"),"utf8")) as unknown,nowMs);
  if(disk!==null&&disk.ageSeconds<=STALE_SECONDS)out.set(origin,Math.floor(disk.freeBytes/MEGABYTE));
 }catch{}
 return out;
}

/** 💽️ Adds the free disk the reader knows to the candidates; candidates it does not know stay without the field. */
export async function withFreeDiskV1(ready:readonly RemoteCandidateV1[],read:()=>Promise<ReadonlyMap<string,number>|undefined>|ReadonlyMap<string,number>|undefined):Promise<readonly RemoteCandidateV1[]>{
 try{const known=await read();return known===undefined?ready:ready.map(row=>known.has(row.origin)?{...row,freeDiskMegabytes:known.get(row.origin)!}:row);}catch{return ready;}
}
