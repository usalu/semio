/** 🪢 Ticket-only B observation; authentication and source binding remain owner responsibilities. */
import {sameOriginalFrontier} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import {validateNativeSeedFactsV1} from "./native-seed-acceptance";
import type {NativeSeedFactsV1} from "./native-seed-acceptance";

export type NativeBReadV1=Readonly<Pick<NativeSeedFactsV1,"checkpoint"|"source">>;
export interface NativeReadFenceV1 { assertCurrent():void }
export interface NativeBReadOwnerV1 extends NativeReadFenceV1 { read(signal:AbortSignal):Promise<NativeBReadV1> }

/** 🔎 Compares B's owner-issued projection against A's validated seed and complete frontier. */
export function validateNativeBReadV1(seed:NativeSeedFactsV1, value:unknown):asserts value is NativeBReadV1 {
  validateNativeSeedFactsV1(seed);
  if(!value || typeof value!=="object" || Array.isArray(value) || Object.getPrototypeOf(value)!==Object.prototype || Object.keys(value).sort().join(",")!=="checkpoint,source") throw Error("b.fields");
  const b=value as NativeBReadV1;
  validateNativeSeedFactsV1({...seed,checkpoint:b.checkpoint,source:b.source});
  const a=seed.checkpoint,c=b.checkpoint;
  if(c.spaceId!==a.spaceId || c.documentId!==a.documentId || c.checkpointId!==a.checkpointId || c.descriptorDigestV1!==a.descriptorDigestV1 || c.head!==a.head || c.aggregateSha256!==a.aggregateSha256 || !sameOriginalFrontier(c.frontier,a.frontier)) throw Error("b.checkpoint");
}

/** 👥 Holds both owner fences through a bounded B read and publication. */
export async function observeNativeBReadV1(seed:NativeSeedFactsV1,a:NativeReadFenceV1,b:NativeBReadOwnerV1,caller:AbortSignal):Promise<NativeBReadV1> {
  const held=structuredClone(seed),signal=AbortSignal.any([caller,AbortSignal.timeout(30_000)]);
  const check=()=>{signal.throwIfAborted();a.assertCurrent();b.assertCurrent();signal.throwIfAborted();};
  validateNativeSeedFactsV1(held);check();
  const value=await new Promise<NativeBReadV1>((resolve,reject)=>{
    const abort=()=>{signal.removeEventListener("abort",abort);reject(signal.reason);};
    signal.addEventListener("abort",abort,{once:true});
    if(signal.aborted) abort();
    else void Promise.resolve().then(()=>{check();return b.read(signal)}).then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));
  });
  check();
  const result=structuredClone(value);
  validateNativeBReadV1(held,result);check();return result;
}
