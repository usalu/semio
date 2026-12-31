/** 🪢️ The held sealed groups of a worker as its previous state: a requester that names the digest of a group this machine still holds is served with exactly that group, so it gets the implementation it runs itself while this machine cannot promote a newer one. The group is pinned once for this process and inherited by the job (a descendant of this process, which the pin names as its owner), which therefore captures and promotes nothing.
 * @see ../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts
 * @see ../🧪️tests/🟦️.ts */
import {partitionDigestVariableV1,partitionRootVariableV1,partitionStoredV1,readPartitionPinV1,releasePartitionPinV1,repinPartitionGroupV1} from "../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
import {pinOwnerTokenV1,pinScopePolicyV1} from "../../../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {trampolineKernelEntriesV1} from "../../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import type {CheckoutTestPreviousStatePortV1} from "../👷️worker/🟦️.ts";
import {sealedToolSourcesV1} from "../🧷️tool-sources/🟦️.ts";

/** 🔌️ The store operations the held groups are read and pinned with. */
export type CheckoutTestPinnedStorePortV1=Readonly<{stored:()=>readonly Readonly<{digest:string;door:string;kernels:readonly string[];pointers?:readonly Readonly<{entry:string;digest:string}>[]}>[];sources?:(pointers:readonly Readonly<{entry:string;digest:string}>[])=>string|undefined;needed:()=>readonly string[];pin:(digest:string)=>Readonly<{token:string;door:string}>|undefined;alive:(token:string)=>boolean;release:(token:string)=>void}>;

/** 🔢️ The most held digests a worker offers to the placement. */
export const checkoutTestHeldMaximumV1=4;

const storePort=(root:string):CheckoutTestPinnedStorePortV1=>({
 stored:()=>partitionStoredV1(root),
 sources:pointers=>sealedToolSourcesV1(root,pointers),
 needed:()=>trampolineKernelEntriesV1(["test-file"],{}),
 pin:digest=>{const pinned=repinPartitionGroupV1(root,digest);return pinned&&{token:pinned.token,door:pinned.group.door.digest};},
 alive:token=>readPartitionPinV1(root,token)!==undefined,
 release:token=>{releasePartitionPinV1(root,token);},
});

/** 🏛️ The sealed store of the checkout at `root` for a machine that offers no group to anybody (the coordinator): it reads the same groups and pins none, so no old snapshot is held against collection. */
export const checkoutTestUnpinnedStoreV1=(root:string,store:CheckoutTestPinnedStorePortV1=storePort(root)):CheckoutTestPinnedStorePortV1=>Object.freeze({...store,pin:()=>({token:"",door:""}),alive:()=>true,release:()=>{}});

/** 🏗️ The previous-state port over the sealed store of the checkout at `root`: `held` pins the newest whole groups and lists only the digests it holds pinned (so no collection removes an offered group), `previous` answers the last good group that may run the request: the named digest; for the worker as a whole (`any`) the newest whole group; for a request that names its tool sources the newest group that carries exactly those; for a request that names neither, none; a group that does not pin is not tried again while the store lists it, and a group that left the store is released. */
export function createCheckoutTestPinnedStateV1(root:string,store:CheckoutTestPinnedStorePortV1=storePort(root)):Readonly<{previous:CheckoutTestPreviousStatePortV1;held:()=>readonly string[]}>{
 const pins=new Map<string,Readonly<{token:string;door:string}>>(),broken=new Set<string>();
 const whole=()=>{
  const needed=store.needed(),stored=store.stored(),known=stored.map(row=>row.digest),digests=stored.filter(row=>needed.every(entry=>row.kernels.includes(entry))).map(row=>row.digest);
  for(const[digest,pin]of pins)if(!known.includes(digest)){pins.delete(digest);store.release(pin.token);}
  for(const digest of broken)if(!known.includes(digest))broken.delete(digest);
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
 const identities=new Map<string,string|undefined>();
 const carries=(digest:string,entries:readonly string[],sources:string):boolean=>{
  const key=`${digest} ${entries.join(" ")}`;
  if(!identities.has(key)){const rows=store.stored().find(row=>row.digest===digest)?.pointers?.filter(row=>entries.includes(row.entry));identities.set(key,rows?.length===entries.length?store.sources?.(rows):undefined);}
  return identities.get(key)===sources;
 };
 return Object.freeze({
  async previous(_cut:string,_signal:AbortSignal,wanted?:string,need?:Parameters<CheckoutTestPreviousStatePortV1>[3]){
   const digests=wanted!==undefined?whole().filter(digest=>digest===wanted):need===undefined?[]:need==="any"?whole():(whole(),store.stored().map(row=>row.digest).filter(digest=>carries(digest,need.entries,need.sources)));
   for(const digest of digests){
    const pin=pinned(digest);
    if(pin!==undefined)return{state:digest,serves:true,environment:{SEMIO_SEALED_PARTITION_PIN:pin.token,[partitionDigestVariableV1]:digest,[partitionRootVariableV1]:root,SEMIO_SEALED_DOOR_DIGEST:pin.door,[pinScopePolicyV1.owner]:pinOwnerTokenV1()}};
   }
   return undefined;
  },
  held(){
   const offered:string[]=[];
   for(const digest of whole()){if(offered.length===checkoutTestHeldMaximumV1)break;if(pinned(digest)!==undefined)offered.push(digest);}
   return offered;
  },
 });
}

