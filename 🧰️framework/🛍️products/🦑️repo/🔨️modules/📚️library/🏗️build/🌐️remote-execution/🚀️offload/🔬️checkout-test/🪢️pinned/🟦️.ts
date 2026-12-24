/** 🪢️ The held sealed groups of a worker as its previous state: a requester that names the digest of a group this machine still holds is served with exactly that group, so it gets the implementation it runs itself while this machine cannot promote a newer one. The group is pinned once for this process and inherited by the job (a descendant of this process, which the pin names as its owner), which therefore captures and promotes nothing.
 * @see ../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts
 * @see ../🧪️tests/🟦️.ts */
import {partitionDigestVariableV1,partitionRootVariableV1,partitionStoredV1,readPartitionPinV1,releasePartitionPinV1,repinPartitionGroupV1} from "../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {pinOwnerTokenV1,pinScopePolicyV1} from "../../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {trampolineKernelEntriesV1} from "../../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import type {CheckoutTestPreviousStatePortV1} from "../👷️worker/🟦️.ts";

/** 🔌️ The store operations the held groups are read and pinned with. */
export type CheckoutTestPinnedStorePortV1=Readonly<{stored:()=>readonly Readonly<{digest:string;door:string;kernels:readonly string[]}>[];needed:()=>readonly string[];pin:(digest:string)=>Readonly<{token:string;door:string}>|undefined;alive:(token:string)=>boolean;release:(token:string)=>void}>;

/** 🔢️ The most held digests a worker offers to the placement. */
export const checkoutTestHeldMaximumV1=4;

const storePort=(root:string):CheckoutTestPinnedStorePortV1=>({
 stored:()=>partitionStoredV1(root),
 needed:()=>trampolineKernelEntriesV1(["test-file"],{}),
 pin:digest=>{const pinned=repinPartitionGroupV1(root,digest);return pinned&&{token:pinned.token,door:pinned.group.door.digest};},
 alive:token=>readPartitionPinV1(root,token)!==undefined,
 release:token=>{releasePartitionPinV1(root,token);},
});

/** 🏗️ The previous-state port over the sealed store of the checkout at `root`: `held` pins the newest whole groups and lists only the digests it holds pinned (so no collection removes an offered group), `previous` answers only a named digest it can pin; a group that does not pin is not tried again while the store lists it, and a group that left the store is released. */
export function createCheckoutTestPinnedStateV1(root:string,store:CheckoutTestPinnedStorePortV1=storePort(root)):Readonly<{previous:CheckoutTestPreviousStatePortV1;held:()=>readonly string[]}>{
 const pins=new Map<string,Readonly<{token:string;door:string}>>(),broken=new Set<string>();
 const whole=()=>{
  const needed=store.needed(),digests=store.stored().filter(row=>needed.every(entry=>row.kernels.includes(entry))).map(row=>row.digest);
  for(const[digest,pin]of pins)if(!digests.includes(digest)){pins.delete(digest);store.release(pin.token);}
  for(const digest of broken)if(!digests.includes(digest))broken.delete(digest);
  return digests;
 };
 const pinned=(digest:string)=>{
  const held=pins.get(digest);
  if(held!==undefined&&store.alive(held.token))return held;
  if(broken.has(digest))return undefined;
  const pin=store.pin(digest);
  if(pin===undefined)broken.add(digest);else pins.set(digest,pin);
  return pin;
 };
 return Object.freeze({
  async previous(_cut:string,_signal:AbortSignal,wanted?:string){
   const pin=wanted!==undefined&&whole().includes(wanted)?pinned(wanted):undefined;
   return pin===undefined?undefined:{state:wanted!,serves:true,environment:{SEMIO_SEALED_PARTITION_PIN:pin.token,[partitionDigestVariableV1]:wanted!,[partitionRootVariableV1]:root,SEMIO_SEALED_DOOR_DIGEST:pin.door,[pinScopePolicyV1.owner]:pinOwnerTokenV1()}};
  },
  held(){
   const offered:string[]=[];
   for(const digest of whole()){if(offered.length===checkoutTestHeldMaximumV1)break;if(pinned(digest)!==undefined)offered.push(digest);}
   return offered;
  },
 });
}

