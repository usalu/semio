import {treePidsV1} from "../🟦️.ts";

/** 🪪️ An observed process identity; a PID alone is not a lifetime. */
export type ResidentProcessIdentityV1=Readonly<{pid:number;start:string}>;
/** 📡️ One platform process-table row and its resident memory in KiB. */
export type ResidentProcessRowV1=ResidentProcessIdentityV1&Readonly<{parent:number;rssKilobytes:number}>;

/** 🌳️ Measures one stable resident tree, excluding independently priced descendant trees.
 * The caller must obtain the owner and complete exclusion identities from its own authorities; this observation issues no grant.
 * @see ./🧪️fixtures/🔣️.json */
export function stableResidentTreeMegabytesV1(owner:ResidentProcessIdentityV1,excluded:readonly ResidentProcessIdentityV1[],before:readonly ResidentProcessRowV1[],after:readonly ResidentProcessRowV1[]):number|null{
 const valid=(identity:ResidentProcessIdentityV1)=>Number.isSafeInteger(identity.pid)&&identity.pid>0&&typeof identity.start==="string"&&identity.start.length>0;
 if(!valid(owner)||excluded.some(identity=>!valid(identity)||identity.pid===owner.pid)||new Set(excluded.map(identity=>identity.pid)).size!==excluded.length)return null;
 const table=(rows:readonly ResidentProcessRowV1[])=>{
  const found=new Map<number,ResidentProcessRowV1>();
  for(const row of rows){
   if(!Number.isSafeInteger(row.pid)||row.pid<1||!Number.isSafeInteger(row.parent)||row.parent<0||!Number.isSafeInteger(row.rssKilobytes)||row.rssKilobytes<0||found.has(row.pid))return undefined;
   found.set(row.pid,row);
  }
  return found;
 };
 const first=table(before),last=table(after);
 if(!first||!last||first.get(owner.pid)?.start!==owner.start||last.get(owner.pid)?.start!==owner.start)return null;
 const firstTree=new Set(treePidsV1(before,owner.pid)),lastTree=new Set(treePidsV1(after,owner.pid));
 if(excluded.some(identity=>first.get(identity.pid)?.start!==identity.start||last.get(identity.pid)?.start!==identity.start||!firstTree.has(identity.pid)||!lastTree.has(identity.pid)))return null;
 const members=treePidsV1(after,owner.pid,{attached:[],excluded:new Set(excluded.map(identity=>identity.pid))});
 let total=0;
 for(const pid of members){
  const current=last.get(pid)!,previous=first.get(pid);
  if(!current.start||previous?.start!==current.start||previous.parent!==current.parent)return null;
  total+=current.rssKilobytes;
  if(!Number.isSafeInteger(total))return null;
 }
 return Math.ceil(total/1024);
}
