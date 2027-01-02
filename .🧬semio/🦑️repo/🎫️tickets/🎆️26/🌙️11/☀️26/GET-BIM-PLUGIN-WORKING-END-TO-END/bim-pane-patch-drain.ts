import { parseBrowserActorUiPatchOfferV1, parseBrowserActorUiPatchResultV1, browserActorUiPatchOwnerMatchesV1, type BrowserActorUiPatchOfferV1, type BrowserActorUiPatchResultV1 } from "@semio-tech/framework/browser-bundle/patch-handoff";
import { decodeActorUiPatchReceipt } from "../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts";
import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

type Life=Readonly<{activationGeneration:bigint;instanceId:number;guestLifetime:bigint}>;
export type PanePatchOwner=Readonly<{scope:Readonly<{spaceId:string;documentId:string}>;clientInstanceId:string;verifiedSurfaceId:string;activationGeneration:string;instanceId:number;lifetime:Life}>;
type Offer={offer:BrowserActorUiPatchOfferV1;result?:BrowserActorUiPatchResultV1;accepted:Set<string>;token:object};
type Turn={mounts:Map<string,MountTransition>;offers:Map<object,Offer>;failed:boolean};
type Bucket={mount:MountTransition;holds:Set<object>;fenced:boolean;poisoned:boolean;settled:boolean;promise?:Promise<void>;resolve?:()=>void;reject?:(reason:Error)=>void};
const u64=(value:unknown):value is bigint=>typeof value==="bigint"&&value>0n&&value<=0xffffffffffffffffn;
const sameLife=(a:Life,b:Life)=>a.activationGeneration===b.activationGeneration&&a.instanceId===b.instanceId&&a.guestLifetime===b.guestLifetime;
const mountKey=(m:MountTransition)=>JSON.stringify([m.session,m.sequence,m.type,m.windowId,m.kind,m.incarnation]);
const shape=(v:unknown,keys:string[]):v is Record<string,any>=>!!v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const text=(v:unknown,max:number):v is string=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).length<=max;
function captureMount(m:MountTransition):MountTransition {
 if(!shape(m,["session","sequence","type","windowId","kind","incarnation"])||m.type!=="mount"||!Number.isSafeInteger(m.sequence)||m.sequence<1||!text(m.session,128)||!text(m.incarnation,128)||!text(m.windowId,256)||!text(m.kind,256))throw Error("pane-patch-invalid-mount");
 return Object.freeze({...m});
}

/** 🧷 Holds exact pane epochs from before a guest turn until all feedback and continuation settle. */
export class PanePatchDrain {
 private readonly turns=new Map<object,Turn>();
 private readonly buckets=new Map<string,Bucket>();
 private readonly fences=new Map<string,string>();
 private outstanding=0;
 private references=0;
 private closed=false;
 private readonly owner:PanePatchOwner;
 constructor(private readonly child:object,owner:PanePatchOwner,private readonly mounts:()=>readonly MountTransition[],private readonly nonPane:(surface:string)=>boolean,private readonly assertCurrent:()=>void,private readonly assertFence:(mount:MountTransition)=>void,private readonly assertControl:(mount:MountTransition,token:object)=>void,private readonly limit=4096){
  if(!child||typeof child!=="object"||!Number.isSafeInteger(limit)||limit<1||limit>4096||!owner||!owner.lifetime||!owner.scope||!u64(owner.lifetime.activationGeneration)||!u64(owner.lifetime.guestLifetime)||!Number.isInteger(owner.instanceId)||owner.instanceId<0||owner.instanceId>0xffffffff||owner.activationGeneration!==owner.lifetime.activationGeneration.toString()||owner.instanceId!==owner.lifetime.instanceId||!text(owner.clientInstanceId,128)||!text(owner.verifiedSurfaceId,256)||!text(owner.scope.spaceId,512)||!text(owner.scope.documentId,512))throw Error("pane-patch-invalid-owner");
  this.owner=Object.freeze({...owner,scope:Object.freeze({...owner.scope}),lifetime:Object.freeze({...owner.lifetime})});
 }
 begin(child:object):object {
  this.check(child);
  if(this.turns.size>=this.limit)throw Error("pane-patch-turn-capacity");
  const source=this.mounts();if(!Array.isArray(source)||source.length>64)throw Error("pane-patch-roster-capacity");
  const mounts=new Map<string,MountTransition>(),additions=new Map<string,MountTransition>(),seen=new Set<string>();
  for(const raw of source){
   const mount=captureMount(raw),id=mountKey(mount),fenced=this.fences.get(mount.windowId);
   if(seen.has(mount.windowId))throw Error("pane-patch-roster-conflict");seen.add(mount.windowId);
   if(fenced){if(fenced!==id)throw Error("pane-patch-fence-conflict");continue}
   if(this.nonPane(mount.windowId))throw Error("pane-patch-surface-collision");
   const bucket=this.buckets.get(id);
   if(bucket?.poisoned)throw Error("pane-patch-unconfirmed");
   mounts.set(mount.windowId,mount);if(!bucket)additions.set(id,mount);
  }
  if(this.buckets.size+additions.size>this.limit||this.references+mounts.size>this.limit)throw Error("pane-patch-capacity");
  this.check(child);
  for(const [id,mount] of additions)this.buckets.set(id,{mount,holds:new Set(),fenced:false,poisoned:false,settled:false});
  const token=Object.freeze({}),turn:Turn={mounts,offers:new Map(),failed:false};this.turns.set(token,turn);
  for(const mount of mounts.values())this.buckets.get(mountKey(mount))!.holds.add(token);
  this.references+=mounts.size;
  return token;
 }
 /** 🎟️ Admits only the exact close-control turn after its pre-close pane fence drains. */
 beginControl(child:object,raw:MountTransition,control:object):object {
  this.check(child);const mount=captureMount(raw);this.assertFence(mount);
  if(!control||typeof control!=="object")throw Error("pane-patch-control-unavailable");
  this.assertControl(mount,control);
  const id=mountKey(mount),bucket=this.buckets.get(id);
  if(!bucket||this.fences.get(mount.windowId)!==id||!bucket.fenced||!bucket.settled||bucket.poisoned||bucket.holds.size)throw Error("pane-patch-control-unavailable");
  const token=this.begin(child),turn=this.turn(token);
  if(this.references>=this.limit){this.finish(child,token,true);throw Error("pane-patch-capacity")}
  turn.mounts.set(mount.windowId,mount);bucket.holds.add(token);this.references++;this.arm(bucket);
  return token;
 }
 beforeOffer(child:object,token:object,raw:unknown):object {
  this.check(child);const turn=this.turn(token);
  try{
   const offer=parseBrowserActorUiPatchOfferV1(raw),receipt=decodeActorUiPatchReceipt(Uint8Array.from(offer.receipt));
   if(!this.matchesOwner(offer)||!sameLife(receipt.lifetime,this.owner.lifetime))throw Error("pane-patch-offer-owner");
   for(const patch of offer.patches){
    const mount=turn.mounts.get(patch.surface);
    if(mount){if(this.nonPane(patch.surface))throw Error("pane-patch-surface-collision")}
    else if(this.fences.has(patch.surface)||!this.nonPane(patch.surface))throw Error("pane-patch-unbound-surface");
   }
   for(const row of turn.offers.values())if(JSON.stringify(row.offer.receipt)===JSON.stringify(offer.receipt)){
    if(JSON.stringify(row.offer)!==JSON.stringify(offer))throw Error("pane-patch-offer-conflict");
    return row.token;
   }
   if(turn.offers.size>=512||this.outstanding>=this.limit)throw Error("pane-patch-offer-capacity");
   const ticket=Object.freeze({});turn.offers.set(ticket,{offer,accepted:new Set(),token:ticket});this.outstanding++;return ticket;
  }catch(error){turn.failed=true;throw error}
 }
 browserResult(child:object,token:object,ticket:object,raw:unknown):boolean {
  this.check(child);const turn=this.turn(token),row=turn.offers.get(ticket);if(!row||!raw||typeof raw!=="object"||Array.isArray(raw))return false;
  const {clientInstanceId,...body}=raw as Record<string,unknown>;if(clientInstanceId!==this.owner.clientInstanceId)return false;
  let result:BrowserActorUiPatchResultV1;try{result=parseBrowserActorUiPatchResultV1(body)}catch{return false}
  if(!browserActorUiPatchOwnerMatchesV1(row.offer,result)||row.offer.receipt.length!==result.receipt.length||row.offer.receipt.some((v,i)=>v!==result.receipt[i])||row.offer.patches.some((p,i)=>result.verdicts[i]?.outcome==="acknowledged"&&p.revision!==result.verdicts[i]?.revision))return false;
  if(row.result&&JSON.stringify(row.result)!==JSON.stringify(result)){turn.failed=true;return false}
  row.result=result;return true;
 }
 guestFeedback(child:object,token:object,ticket:object,raw:unknown):boolean {
  this.check(child);const row=this.turn(token).offers.get(ticket);if(!row?.result||!shape(raw,["tag","val"])||!shape(raw.val,raw.tag==="patch-ack"?["receipt","surface","revision"]:["receipt","surface","revision","reason"])||!shape(raw.val.receipt,["lifetime","patchSequence"])||!shape(raw.val.receipt.lifetime,["activationGeneration","instanceId","guestLifetime"])||!shape(raw.val.surface,["instance","surface"]))return false;
  const event=raw.val,surface=event.surface.surface,index=row.offer.patches.findIndex(p=>p.surface===surface),verdict=row.result.verdicts[index],receipt=decodeActorUiPatchReceipt(Uint8Array.from(row.offer.receipt));
  if(!verdict||!sameLife(event.receipt.lifetime,receipt.lifetime)||event.receipt.patchSequence!==receipt.patchSequence||event.surface.instance!==this.owner.instanceId||event.revision!==BigInt(verdict.revision)||raw.tag!==(verdict.outcome==="acknowledged"?"patch-ack":"patch-rejected")||(verdict.outcome==="rejected"&&event.reason!==verdict.reason))return false;
  row.accepted.add(surface);return true;
 }
 finish(child:object,token:object,confirmed:boolean):boolean {
  if(child!==this.child)return false;
  const turn=this.turns.get(token);if(!turn)return false;
  let current=true;try{this.check(child)}catch{current=false}
  const ok=confirmed===true&&current&&!turn.failed&&[...turn.offers.values()].every(row=>!!row.result&&row.result.verdicts.every(v=>row.accepted.has(v.surface)));
  this.turns.delete(token);this.outstanding-=turn.offers.size;this.references-=turn.mounts.size;
  for(const mount of turn.mounts.values()){const id=mountKey(mount),bucket=this.buckets.get(id)!;if(!ok)bucket.poisoned=true;bucket.holds.delete(token);this.settle(bucket);if(!bucket.fenced&&!bucket.poisoned&&!bucket.holds.size)this.buckets.delete(id)}
  return ok;
 }
 fence(child:object,raw:MountTransition,signal?:AbortSignal):Promise<void> {
  this.check(child);const mount=captureMount(raw);this.assertFence(mount);const id=mountKey(mount),existing=this.fences.get(mount.windowId);
  if(existing&&existing!==id)throw Error("pane-patch-fence-conflict");
  let bucket=this.buckets.get(id);
  if(!bucket){if(this.buckets.size>=this.limit)throw Error("pane-patch-capacity");this.buckets.set(id,bucket={mount,holds:new Set(),fenced:false,poisoned:false,settled:false})}
  if(!bucket.fenced){
   bucket.fenced=true;this.fences.set(mount.windowId,id);
   this.arm(bucket);this.settle(bucket);
  }
  const promise=bucket.promise!;
  if(!signal)return promise;
  if(signal.aborted)return Promise.reject(signal.reason);
  return new Promise<void>((resolve,reject)=>{const cancel=()=>{signal.removeEventListener("abort",cancel);reject(signal.reason)};signal.addEventListener("abort",cancel,{once:true});promise.then(()=>{signal.removeEventListener("abort",cancel);resolve()},error=>{signal.removeEventListener("abort",cancel);reject(error)})});
 }
 completeFence(child:object,raw:MountTransition):boolean {
  this.check(child);const mount=captureMount(raw);this.assertFence(mount);const id=mountKey(mount),bucket=this.buckets.get(id);
  if(!bucket||this.fences.get(mount.windowId)!==id||!bucket.fenced||!bucket.settled||bucket.poisoned||bucket.holds.size)return false;
  this.fences.delete(mount.windowId);this.buckets.delete(id);return true;
 }
 close():void {
  if(this.closed)return;this.closed=true;
  for(const bucket of this.buckets.values()){bucket.poisoned=true;bucket.holds.clear();this.settle(bucket)}
  this.turns.clear();this.outstanding=0;this.references=0;
 }
 private arm(bucket:Bucket):void {bucket.settled=false;bucket.promise=new Promise<void>((resolve,reject)=>{bucket.resolve=resolve;bucket.reject=reject});bucket.promise.catch(()=>{})}
 private settle(bucket:Bucket):void {if(!bucket.fenced||bucket.settled||bucket.holds.size)return;bucket.settled=true;if(bucket.poisoned)bucket.reject?.(Error("pane-patch-unconfirmed"));else bucket.resolve?.()}
 private check(child:object):void {if(this.closed||child!==this.child)throw Error("pane-patch-owner-retired");this.assertCurrent()}
 private turn(token:object):Turn {const turn=this.turns.get(token);if(!turn)throw Error("pane-patch-turn-unavailable");return turn}
 private matchesOwner(o:BrowserActorUiPatchOfferV1):boolean {return o.scope.spaceId===this.owner.scope.spaceId&&o.scope.documentId===this.owner.scope.documentId&&o.verifiedSurfaceId===this.owner.verifiedSurfaceId&&o.activationGeneration===this.owner.activationGeneration&&o.instanceId===this.owner.instanceId}
}
