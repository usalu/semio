import {readdirSync,rmSync,rmdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {freeSpaceSyncV1} from "../../../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {HOST_POLICY_V1} from "../../../../📨️protocol/🎚️policy/🟨️.mjs";

/** 🪣️ The declared bounds of the runtime cache (single source: `../../../../🧬️schema/🔣️.json`, `HostPolicy.runtimeCache`). */
export const RUNTIME_CACHE_POLICY_V1=Object.freeze({...HOST_POLICY_V1.runtimeCache});

const oldestFirst=(a,b)=>a.mtimeMs-b.mtimeMs||(a.directory<b.directory?-1:a.directory>b.directory?1:a.name<b.name?-1:a.name>b.name?1:0);

/** 🧮️ The most bytes the runtime cache may take: `maximumBasisPoints` of the volume, and never more than what the cache holds now plus what the volume has free beyond `reserveBytes`; whole numbers, never negative.
 * @see ./🧪️tests/🔣️.json */
export function runtimeBudgetBytesV1({totalBytes,availableBytes,cacheBytes,maximumBasisPoints,reserveBytes}){
 const share=Number(BigInt(totalBytes)*BigInt(maximumBasisPoints)/10000n),room=cacheBytes+availableBytes-reserveBytes;
 return Math.max(0,Math.min(share,room));
}

/** ⚖️ Which entries to evict before a write of `incomingBytes`: first every entry beyond the newest `keepNewest` of its directory, then the oldest remaining ones (across directories) until the rest and the new entry fit `budgetBytes`; an entry in use (`inUse`) is never named. The result is in eviction order as `directory/name`.
 * @see ../../../../🧪️tests/🪣️runtime-cache/🟦️.ts */
export function runtimeEvictionV1({entries,incomingBytes=0,budgetBytes,keepNewest}){
 const evict=[],survivors=[],groups=new Map();
 for(const entry of entries){if(!groups.has(entry.directory))groups.set(entry.directory,[]);groups.get(entry.directory).push(entry);}
 for(const group of groups.values()){
  group.sort(oldestFirst);
  const excess=Math.max(0,group.length-keepNewest);
  group.forEach((entry,index)=>(index<excess&&!entry.inUse?evict:survivors).push(entry));
 }
 evict.sort(oldestFirst);
 let bytes=survivors.reduce((sum,entry)=>sum+entry.bytes,0)+incomingBytes;
 const rest=survivors.filter(entry=>!entry.inUse).sort(oldestFirst);
 for(const entry of rest){if(bytes<=budgetBytes)break;evict.push(entry);bytes-=entry.bytes;}
 return evict.map(entry=>entry.directory+"/"+entry.name);
}

/** 🧹️ Makes room in the runtime directory before one write: reads every `plans-<hash>` and `seals-<hash>` directory, measures the volume, evicts per `runtimeEvictionV1` (the entry named `keep` of `current`, every entry touched within `inUseMilliseconds` and every name in `live` are in use) and removes the empty directories of dead generations (not `current`, not touched within `inUseMilliseconds`). Returns the evicted `directory/name`s; never throws for a vanished entry. @see ../🟨️.mjs */
export function enforceRuntimeCacheV1({runtimeDirectory,current,keep,live=[],incomingBytes=0,policy=RUNTIME_CACHE_POLICY_V1,now=Date.now,free=freeSpaceSyncV1}){
 const pattern=new RegExp(policy.directoryPattern,"u"),entries=[],names=[];
 let directories;
 try{directories=readdirSync(runtimeDirectory).filter(name=>pattern.test(name));}catch{return[];}
 const held=new Set(live);
 for(const directory of directories){
  let files;
  try{files=readdirSync(join(runtimeDirectory,directory));}catch{continue;}
  names.push(directory);
  for(const name of files){
   try{
    const stat=statSync(join(runtimeDirectory,directory,name));
    if(!stat.isFile())continue;
    const own=directory===current&&name===keep;
    entries.push({directory,name,bytes:stat.size,mtimeMs:stat.mtimeMs,inUse:own||held.has(name)||now()-stat.mtimeMs<policy.inUseMilliseconds});
   }catch{}
  }
 }
 const quote=free(runtimeDirectory),cacheBytes=entries.reduce((sum,entry)=>sum+entry.bytes,0);
 const budgetBytes=quote===undefined||quote.totalBytes===undefined?Number.MAX_SAFE_INTEGER:runtimeBudgetBytesV1({totalBytes:quote.totalBytes,availableBytes:quote.availableBytes,cacheBytes,maximumBasisPoints:policy.maximumBasisPoints,reserveBytes:policy.reserveBytes});
 const evicted=runtimeEvictionV1({entries,incomingBytes,budgetBytes,keepNewest:policy.keepNewestPerDirectory});
 for(const path of evicted)rmSync(join(runtimeDirectory,path),{force:true});
 for(const directory of names){
  if(directory===current)continue;
  try{const path=join(runtimeDirectory,directory);if(now()-statSync(path).mtimeMs>=policy.inUseMilliseconds)rmdirSync(path);}catch{}
 }
 return evicted;
}
