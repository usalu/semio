import type {BrowserStoreV1} from "../../🟦️.ts";
import {browserCustodyHolderV1,requireBrowserCustodyV1,requireCompleteBrowserAcknowledgementV1,type BrowserCustodyPermitV1,type BrowserCustodyReleasePortV1} from "../🟦️.ts";

export async function recoverBrowserCustodyV1(store:Pick<BrowserStoreV1,"readCustody"|"retirePendingCustody"|"readRetiringCustody"|"finishCustody">,blobs:BrowserCustodyReleasePortV1,id:string,permit:BrowserCustodyPermitV1,signal?:AbortSignal):Promise<void>{
 signal?.throwIfAborted();requireBrowserCustodyV1(permit,id);
 const current=await store.readCustody(id,permit);
 signal?.throwIfAborted();
 if(current?.state==="active")return;
 if(current?.state==="pending"&&!await store.retirePendingCustody(id,current.generation,permit))throw new Error("browser custody: retirement refused");
 signal?.throwIfAborted();
 const retiring=await store.readRetiringCustody(id,permit);
 signal?.throwIfAborted();
 if(retiring===null)return;
 requireBrowserCustodyV1(permit,id);
 const receipt=await blobs.acknowledge(browserCustodyHolderV1(id,retiring.generation), {signal});
 signal?.throwIfAborted();
 requireCompleteBrowserAcknowledgementV1(receipt);
 requireBrowserCustodyV1(permit,id);
 if(!await store.finishCustody(id,retiring.generation,permit,receipt))throw new Error("browser custody: completion refused");
}
