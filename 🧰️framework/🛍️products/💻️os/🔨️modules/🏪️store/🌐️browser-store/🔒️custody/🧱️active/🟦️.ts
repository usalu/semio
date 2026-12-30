import type {BrowserStoreV1,BrowserCustodyAuthorityV1} from "../../🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1} from "../🟦️.ts";

export async function withActiveBrowserCustodyV1<T>(store:Pick<BrowserStoreV1,"readCustody">,locks:Pick<LockManager,"request">|undefined,id:string,run:(scope:Readonly<{custody:BrowserCustodyAuthorityV1;holder:string}>)=>Promise<T>):Promise<T>{
 return withBrowserCustodyV1(locks,id,async permit=>{
  const current=await store.readCustody(id,permit);
  if(current?.state!=="active")throw new Error("browser custody: active document required");
  return run({custody:{generation:current.generation,permit},holder:browserCustodyHolderV1(id,current.generation)});
 });
}
