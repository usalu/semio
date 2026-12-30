import {casPackedPathV1} from "../🗜️packed/🟦️.ts";
import {lstat,unlink} from "node:fs/promises";
import {casSpaceTakenV1} from "../📏️space/🟦️.ts";
import {openCasShardViewV1,type CasShardViewV1} from "../📒️ledger/🟦️.ts";
import {readCasPinsV1,readCasTransientsV1,stampCasPinsV1,stampCasTransientsV1} from "../📌️pins/🟦️.ts";
import {casKeeperCountSyncV1,casLinksBeyondKeepersV1,dropCasKeepersSyncV1,readCasHeldCachedV1} from "../🫂️holders/🟦️.ts";
import type {CasStoreV1} from "../🗃️store/🟦️.ts";

/** 🪦️ What a reclaim did: objects removed with the bytes they took, and why the others stayed (pinned by a live holder, kept by a live entry of a registered reference holder, accessed within the minimum age, hard-linked into a workspace, leased as the input of a live action, already gone). */
export type CasReclaimV1=Readonly<{entries:number;bytes:number;pinned:number;held:number;recent:number;shared:number;leased:number;missing:number}>;

/** 🪦️ Removes the named objects from the host store when nobody needs them any more: an owner that knows its entries no longer reference a blob offers the digest here, and the store applies its own protections (a live pin, an access within the minimum age, a hard link into a workspace) just before every removal, so the shared store stays correct for its other users; a reader that loses the race sees a miss, never a partial object. `dryRun` only counts. */
export async function reclaimCasObjectsV1(store:Pick<CasStoreV1,"root"|"policy"|"objectPath">,hashes:Iterable<string>,options:Readonly<{now?():number;dryRun?:boolean;signal?:AbortSignal;held?:ReadonlyMap<string,string>;onReclaimed?:(hash:string,bytes:number)=>void;readPins?:typeof readCasPinsV1}>={}):Promise<CasReclaimV1>{
 const now=options.now??Date.now,fan=store.policy.fanOutHexLength,views=new Map<string,CasShardViewV1>(),seen=new Set<string>();
 let pins:ReadonlyMap<string,string>=new Map(),pinStamp:string|undefined,entries=0,bytes=0,pinned=0,kept=0,recent=0,shared=0,leased=0,missing=0,checked=0;
 let stamp:string|undefined,leases:ReadonlyMap<string,number>|undefined;
 const pinnedNow=async(hash:string):Promise<boolean>=>{const next=await stampCasPinsV1(store.root);if(next!==pinStamp){pinStamp=next;pins=await(options.readPins??readCasPinsV1)(store.root,now());}return pins.has(hash);};
 const leasedNow=async(hash:string):Promise<boolean>=>{const next=await stampCasTransientsV1(store.root);if(leases===undefined||next!==stamp){stamp=next;leases=await readCasTransientsV1(store.root);}return(leases.get(hash)??0)>now();};
 const held=options.held??(await readCasHeldCachedV1(store.root,store.policy,now())).digests;
 for(const hash of hashes){
  if(seen.has(hash)||!/^[0-9a-f]{64}$/u.test(hash))continue;seen.add(hash);options.signal?.throwIfAborted();
  const raw=store.objectPath(hash),forms=(await Promise.all([raw,casPackedPathV1(raw)].map(async path=>{try{const info=await lstat(path);return info.isFile()?{path,size:casSpaceTakenV1(info),mtimeMs:info.mtimeMs,nlink:info.nlink}:undefined;}catch{return undefined;}}))).filter(form=>form!==undefined);
  if(forms.length===0){missing++;continue;}
  const info={size:forms.reduce((sum,form)=>sum+form.size,0),mtimeMs:Math.max(...forms.map(form=>form.mtimeMs)),nlink:Math.max(...forms.map(form=>form.nlink))};
  if(!held.has(hash)&&casLinksBeyondKeepersV1(info.nlink,()=>casKeeperCountSyncV1(store.root,store.policy,hash))>1){shared++;continue;}
  if(await pinnedNow(hash)){pinned++;continue;}
  if(held.has(hash)){kept++;continue;}
  if(await leasedNow(hash)){leased++;continue;}
  const shard=hash.slice(0,fan);let view=views.get(shard);if(!view){view=await openCasShardViewV1(store.root,shard,{nowMs:now(),quietMs:store.policy.ledgerQuietMs});views.set(shard,view);}
  await view.refresh();
  if(now()-Math.max(info.mtimeMs,view.latest(hash))<store.policy.minAgeMs){recent++;continue;}
  if(options.dryRun!==true){
   if(await pinnedNow(hash)){pinned++;continue;}
   if(await leasedNow(hash)){leased++;continue;}
   dropCasKeepersSyncV1(store.root,store.policy,hash);
   let removed=0;
   for(const form of forms)try{await unlink(form.path);removed++;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
   if(removed===0){missing++;continue;}
   options.onReclaimed?.(hash,info.size);
  }
  entries++;bytes+=info.size;
 }
 return Object.freeze({entries,bytes,pinned,held:kept,recent,shared,leased,missing});
}
