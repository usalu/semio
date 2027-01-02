import { parseBrowserActorUiPatchOfferV1, parseBrowserActorUiPatchResultV1, browserActorUiPatchOwnerMatchesV1, type BrowserActorUiPatchOfferV1, type BrowserActorUiPatchResultV1 } from "@semio-tech/framework/browser-bundle/patch-handoff";
import { decodeActorUiPatchReceipt } from "../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts";
import type { MountTransition, MountPaintChallengeV1 } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

type Lifetime = Readonly<{activationGeneration:bigint;instanceId:number;guestLifetime:bigint}>;
export type PostEpochPaintOwner = Readonly<{scope:Readonly<{spaceId:string;documentId:string}>;clientInstanceId:string;verifiedSurfaceId:string;activationGeneration:string;instanceId:number;lifetime:Lifetime;mount:MountTransition;paneEpoch:bigint}>;
export type PostEpochFreshRender = Readonly<{kind:"fresh";lifetime:Lifetime;mount:MountTransition;paneEpoch:bigint;surface:string;receipt:readonly number[];revision:number}>;
export type PostEpochPaintBinding = Omit<MountPaintChallengeV1,"kind"|"challenge">;
type Slot = { owner:PostEpochPaintOwner; offer?:BrowserActorUiPatchOfferV1; sequence?:bigint; answer?:string; acknowledged:boolean; invalid:boolean; sealed:boolean };
const MAX=(1n<<64n)-1n;
const natural=(x:unknown):x is bigint=>typeof x==="bigint"&&x>0n&&x<=MAX;
const text=(x:unknown,n:number):x is string=>typeof x==="string"&&x.length>0&&x.length<=n;
const sameMount=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;
const sameLifetime=(a:Lifetime,b:Lifetime)=>a.activationGeneration===b.activationGeneration&&a.instanceId===b.instanceId&&a.guestLifetime===b.guestLifetime;
const bytesEqual=(a:readonly number[],b:readonly number[])=>a.length===b.length&&a.every((x,i)=>x===b[i]);
const keys=(value:unknown,names:string[])=>!!value&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join()===names.sort().join();
function capture(raw:PostEpochPaintOwner):PostEpochPaintOwner|null {
  if (!keys(raw,["scope","clientInstanceId","verifiedSurfaceId","activationGeneration","instanceId","lifetime","mount","paneEpoch"])||!keys(raw.scope,["spaceId","documentId"])||!keys(raw.lifetime,["activationGeneration","instanceId","guestLifetime"])||!keys(raw.mount,["session","sequence","type","windowId","kind","incarnation"])) return null;
  const {scope,lifetime,mount}=raw;
  if (!text(scope.spaceId,512)||!text(scope.documentId,512)||!text(raw.clientInstanceId,128)||!text(raw.verifiedSurfaceId,512)||!natural(lifetime.activationGeneration)||!natural(lifetime.guestLifetime)||!natural(raw.paneEpoch)||raw.activationGeneration!==lifetime.activationGeneration.toString()||!Number.isInteger(raw.instanceId)||raw.instanceId<0||raw.instanceId>0xffffffff||raw.instanceId!==lifetime.instanceId||mount.type!=="mount"||!text(mount.session,128)||!Number.isSafeInteger(mount.sequence)||mount.sequence<1||!text(mount.windowId,512)||!text(mount.kind,512)||!text(mount.incarnation,128))return null;
  return Object.freeze({...raw,scope:Object.freeze({...scope}),lifetime:Object.freeze({...lifetime}),mount:Object.freeze({...mount})});
}
const ownerMatches=(owner:PostEpochPaintOwner,o:BrowserActorUiPatchOfferV1|BrowserActorUiPatchResultV1)=>owner.scope.spaceId===o.scope.spaceId&&owner.scope.documentId===o.scope.documentId&&owner.verifiedSurfaceId===o.verifiedSurfaceId&&owner.activationGeneration===o.activationGeneration&&owner.instanceId===o.instanceId;

/** 🧬 Captures post-epoch provenance only from a dedicated authenticated refresh and its settled target patch. */
export class PostEpochPaintLedger {
  private readonly entries=new Map<object,Slot>();
  private closed=false;
  constructor(private readonly child:object,private readonly current:(child:object,owner:PostEpochPaintOwner)=>boolean,private readonly limit=4096){
    if (!child||!Number.isSafeInteger(limit)||limit<1||limit>4096)throw Error("post-epoch-invalid-capacity");
  }
  begin(child:object,token:object,raw:PostEpochPaintOwner):boolean {
    const owner=capture(raw);
    if (!owner||!token||typeof token!=="object"||!this.active(child,owner))return false;
    const previous=this.entries.get(token);
    if(previous)return JSON.stringify(previous.owner,(_,v)=>typeof v==="bigint"?v.toString():v)===JSON.stringify(owner,(_,v)=>typeof v==="bigint"?v.toString():v);
    if(this.entries.size>=this.limit||[...this.entries.values()].some(slot=>slot.owner.mount.windowId===owner.mount.windowId))return false;
    this.entries.set(token,{owner,acknowledged:false,invalid:false,sealed:false});
    return true;
  }
  offer(child:object,token:object,raw:unknown):boolean {
    const slot=this.entries.get(token);
    if(!slot||slot.sealed||!this.active(child,slot.owner))return false;
    let offer:BrowserActorUiPatchOfferV1;
    try{offer=parseBrowserActorUiPatchOfferV1(raw)}catch{return false}
    if(!ownerMatches(slot.owner,offer))return false;
    const patch=offer.patches.find(p=>p.surface===slot.owner.mount.windowId);
    if(!patch||patch.revision<1)return false;
    const receipt=decodeActorUiPatchReceipt(Uint8Array.from(offer.receipt));
    if(!sameLifetime(receipt.lifetime,slot.owner.lifetime))return false;
    if(slot.sequence!==undefined&&receipt.patchSequence<slot.sequence)return false;
    if(slot.sequence===receipt.patchSequence){
      if(JSON.stringify(slot.offer)===JSON.stringify(offer))return !slot.invalid;
      slot.invalid=true;slot.acknowledged=false;return false;
    }
    slot.offer=offer;slot.sequence=receipt.patchSequence;slot.answer=undefined;slot.acknowledged=false;slot.invalid=false;
    return true;
  }
  acknowledge(child:object,token:object,raw:unknown):boolean {
    const slot=this.entries.get(token),offer=slot?.offer;
    if(!slot||!offer||slot.sealed||slot.invalid||!this.active(child,slot.owner))return false;
    if (!raw || typeof raw!=="object" || Array.isArray(raw))return false;
    const {clientInstanceId,...body}=raw as Record<string,unknown>;
    if(clientInstanceId!==slot.owner.clientInstanceId)return false;
    let result:BrowserActorUiPatchResultV1;
    try{result=parseBrowserActorUiPatchResultV1(body)}catch{return false}
    if(!ownerMatches(slot.owner,result)||!bytesEqual(offer.receipt,result.receipt)||!browserActorUiPatchOwnerMatchesV1(offer,result)||offer.patches.some((p,i)=>result.verdicts[i]?.outcome==="acknowledged"&&p.revision!==result.verdicts[i]?.revision))return false;
    const answer=JSON.stringify(result);
    if(slot.answer!==undefined&&slot.answer!==answer){slot.invalid=true;slot.acknowledged=false;return false}
    slot.answer=answer;
    const index=offer.patches.findIndex(p=>p.surface===slot.owner.mount.windowId);
    slot.acknowledged=result.verdicts[index]?.outcome==="acknowledged";
    return slot.acknowledged;
  }
  commit(child:object,token:object,outcome:PostEpochFreshRender):PostEpochPaintBinding|null {
    const slot=this.entries.get(token),offer=slot?.offer;
    if(!slot||!offer||slot.invalid||!slot.acknowledged||!this.active(child,slot.owner)||!keys(outcome,["kind","lifetime","mount","paneEpoch","surface","receipt","revision"])||!keys(outcome.lifetime,["activationGeneration","instanceId","guestLifetime"])||!keys(outcome.mount,["session","sequence","type","windowId","kind","incarnation"])||outcome.kind!=="fresh"||!sameLifetime(outcome.lifetime,slot.owner.lifetime)||!sameMount(outcome.mount,slot.owner.mount)||outcome.paneEpoch!==slot.owner.paneEpoch||outcome.surface!==slot.owner.mount.windowId||!Array.isArray(outcome.receipt)||!bytesEqual(offer.receipt,outcome.receipt))return null;
    const patch=offer.patches.find(p=>p.surface===outcome.surface);
    if(!patch||patch.revision!==outcome.revision)return null;
    slot.sealed=true;
    const {scope,clientInstanceId,verifiedSurfaceId,activationGeneration,instanceId,mount}=slot.owner;
    return {scope:{...scope},clientInstanceId,verifiedSurfaceId,activationGeneration,instanceId,receipt:[...offer.receipt],mount:{...mount},surface:outcome.surface,revision:outcome.revision};
  }
  discard(child:object,token:object):void {if(child===this.child)this.entries.delete(token)}
  retire(child:object,mount:MountTransition):void {if(child!==this.child)return;for(const [token,slot] of this.entries)if(sameMount(slot.owner.mount,mount))this.entries.delete(token)}
  close():void {this.closed=true;this.entries.clear()}
  private active(child:object,owner:PostEpochPaintOwner):boolean{return !this.closed&&child===this.child&&this.current(child,owner)}
}
