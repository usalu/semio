import {createHash} from "node:crypto";
import {readOffloadMemoV1,writeOffloadMemoV1} from "../🚦️admission/🟦️.ts";

/** 🈵️ The reason a refused remote run carries, so a notice can name it and no later file asks the store before the window ends. */
export const FLEET_STORE_FULL_REASON_V1="fleet-store-full";

/** 🈵️ The typed notice of a store refusal in both languages: the store answered 507 or refused to grow into its free-space reserve, and the file runs here instead.
 * @see ../🔬️checkout-test/🔌️client/🟦️.ts */
export const FLEET_STORE_FULL_NOTICE_V1=Object.freeze({en:"fleet store full; running locally",de:"Flottenspeicher voll; Lauf lokal"} as const);

/** 🈵️ Whether the text of a failed remote run is the full-store refusal of the fleet content store (507 Insufficient storage, or the write refused by the free-space reserve). */
export const fleetStoreRefusalV1=(text:string):boolean=>/\banswered 507\b|insufficient storage|free-space reserve/iu.test(text);

/** 🪪️ Names the content namespace without persisting the endpoint or credentials. */
const storeKey=(endpoint:string,instance:string):string=>createHash("sha256").update(JSON.stringify([endpoint.replace(/\/+$/u,""),instance])).digest("hex");

/** 🈵️ Records an HTTP write refusal against the endpoint and instance that received the write. */
export function rememberFleetStoreRefusalV1(root:string,endpoint:string,instance:string):void{
 writeOffloadMemoV1(root,"store-full",{atMs:Date.now(),store:storeKey(endpoint,instance)});
}

/** 🕰️ Checks the observed content namespace within the offload policy window. */
export function fleetStoreRefusedV1(root:string,endpoint:string,instance:string,windowMs:number):boolean{
 const row=readOffloadMemoV1<{atMs:number;store:string}>(root,"store-full",Date.now(),windowMs);
 return row!==undefined&&Number.isSafeInteger(row.atMs)&&row.atMs>=0&&Object.keys(row).length===2&&row.store===storeKey(endpoint,instance);
}
