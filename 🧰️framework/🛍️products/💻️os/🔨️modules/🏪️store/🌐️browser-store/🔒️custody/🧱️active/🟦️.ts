import type {BrowserStoreV1,BrowserCustodyAuthorityV1} from "../../🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1} from "../🟦️.ts";

export async function withActiveBrowserCustodyV1<T>(store:Pick<BrowserStoreV1,"readCustody">,locks:Pick<LockManager,"request">|undefined,id:string,run:(scope:Readonly<{custody:BrowserCustodyAuthorityV1;holder:string}>)=>Promise<T>):Promise<T>{
 return withBrowserCustodyV1(locks,id,async permit=>{
  const current=await store.readCustody(id,permit);
  if(current?.state!=="active")throw new Error("browser custody: active document required");
  return run({custody:{generation:current.generation,permit},holder:browserCustodyHolderV1(id,current.generation)});
 });
}

/** 🧾️ Releases a pick only while the same active document physically holds every saved blob. */
export async function withSavedBrowserByteCustodyV1(
 store:Pick<BrowserStoreV1,"readCustody"|"references">,
 blobs:Readonly<{hold(holder:string,hashes:readonly string[],options?:Readonly<{sourceHolder?:string}>):Promise<readonly string[]>}>,
 locks:Pick<LockManager,"request">|undefined,id:string,hashes:readonly string[],current:()=>boolean,release:()=>Promise<boolean>,
):Promise<boolean>{
 if(!hashes.length||!current())return false;
 return withActiveBrowserCustodyV1(store,locks,id,async ({holder})=>{
  if(!current())return false;
  const saved=new Set(await store.references(id));
  if(!current()||!hashes.every(hash=>saved.has(hash)))return false;
  for(let at=0;at<hashes.length;at+=8){
   if(!current()||(await blobs.hold(holder,hashes.slice(at,at+8),{sourceHolder:holder})).length)return false;
  }
  return current()&&await release();
 });
}
