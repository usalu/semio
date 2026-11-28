import {readOffloadMemoV1,writeOffloadMemoV1} from "../🚦️admission/🟦️.ts";

/** 🈵️ How long every offload path of the machine keeps the answer "the fleet store is full" instead of asking the remote store again for each file. */
export const FLEET_STORE_REFUSAL_WINDOW_MILLISECONDS_V1=60_000;

/** 🈵️ The reason a refused remote run carries, so a notice can name it and no later file asks the store before the window ends. */
export const FLEET_STORE_FULL_REASON_V1="fleet-store-full";

/** 🈵️ The typed notice of a store refusal in both languages: the store answered 507 or refused to grow into its free-space reserve, and the file runs here instead.
 * @see ../🔬️checkout-test/🔌️client/🟦️.ts */
export const FLEET_STORE_FULL_NOTICE_V1=Object.freeze({en:"fleet store full; running locally",de:"Flottenspeicher voll; Lauf lokal"} as const);

/** 🈵️ Whether the text of a failed remote run is the full-store refusal of the fleet content store (507 Insufficient storage, or the write refused by the free-space reserve). */
export const fleetStoreRefusalV1=(text:string):boolean=>/\banswered 507\b|insufficient storage|free-space reserve/iu.test(text);

/** 🈵️ Remembers a refusal for the window, shared by every offload call of the machine through the offload memo directory. */
export const rememberFleetStoreRefusalV1=(memoRoot:string,now:number=Date.now()):void=>{writeOffloadMemoV1(memoRoot,"store-full",{atMs:now});};

/** 🈵️ Whether a refusal is still remembered, so the caller runs locally without touching the remote store. */
export const fleetStoreRefusedV1=(memoRoot:string,now:number=Date.now()):boolean=>readOffloadMemoV1<{atMs:number}>(memoRoot,"store-full",now,FLEET_STORE_REFUSAL_WINDOW_MILLISECONDS_V1)!==undefined;
