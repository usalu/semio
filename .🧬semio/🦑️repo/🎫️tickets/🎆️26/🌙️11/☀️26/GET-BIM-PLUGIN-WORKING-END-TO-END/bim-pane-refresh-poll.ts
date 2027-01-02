import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import type { PostEpochPaintOwner } from "../🗃️state/post-epoch-paint.ts";

export type PaneRefreshRequest = Readonly<{lifetime:Readonly<{activationGeneration:bigint;instanceId:number;guestLifetime:bigint}>;transitionSequence:bigint;paneEpoch:bigint;refreshId:bigint;windowId:string;windowKindId:string}>;
export type PaneRefreshEvent = Readonly<{tag:"pane-refresh";val:Readonly<{request:PaneRefreshRequest;window:Readonly<{surface:Readonly<{instance:number;surface:string}>;bodyKey:string;viewState:Uint8Array}>}>}>;
type PollPort<Child,Result> = Readonly<{invokePoll:(child:Child,events:BrowserActorChildValue[],cold:BrowserActorChildValue|null,assertCurrent:()=>void)=>Promise<Result>}>;
const PANE_REFRESH_POLL_ENABLED = false;
const MAX_U64=0xffffffffffffffffn,MAX_SAFE=BigInt(Number.MAX_SAFE_INTEGER);
const MAX_VIEW_BYTES=((6+2)*256+2*65536+64*2*256+64*2*256+64*(256+3*16)+128*(2*256+2*16+16)+16)*4+(6+2+2+2+1+128+1+128+1+256+1+768+1)*64;
const shape=(v:unknown,keys:string[]):v is Record<string,any>=>!!v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const number=(v:unknown,max:bigint):v is bigint=>typeof v==="bigint"&&v>0n&&v<=max;
const text=(v:unknown,max:number):v is string=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).length<=max;
const same=(a:any,b:any)=>a.activationGeneration===b.activationGeneration&&a.instanceId===b.instanceId&&a.guestLifetime===b.guestLifetime;

/** 🧬 Captures a proposed WIT refresh event against its already authenticated mount owner. */
export function createPaneRefreshEvent(raw:unknown,visible:unknown,owner:PostEpochPaintOwner):PaneRefreshEvent {
  if(!shape(raw,["lifetime","transitionSequence","paneEpoch","refreshId","windowId","windowKindId"])||!shape(raw.lifetime,["activationGeneration","instanceId","guestLifetime"])||!shape(visible,["tag","val"])||visible.tag!=="surface-visible"||!shape(visible.val,["surface","bodyKey","viewState"])||!shape(visible.val.surface,["instance","surface"]))throw Error("pane-refresh-invalid-shape");
  const life=raw.lifetime,mount=owner?.mount,window=visible.val;
  if(!mount||mount.type!=="mount"||!Number.isSafeInteger(mount.sequence)||mount.sequence<1||!number(life.activationGeneration,MAX_U64)||!number(life.guestLifetime,MAX_U64)||!Number.isInteger(life.instanceId)||life.instanceId<0||life.instanceId>0xffffffff||!owner.lifetime||!same(life,owner.lifetime)||owner.instanceId!==life.instanceId||owner.activationGeneration!==life.activationGeneration.toString()||!number(raw.transitionSequence,MAX_SAFE)||raw.transitionSequence!==BigInt(mount.sequence)||!number(raw.paneEpoch,MAX_SAFE)||raw.paneEpoch!==owner.paneEpoch||raw.paneEpoch!==BigInt(mount.sequence)||!number(raw.refreshId,MAX_SAFE)||!text(raw.windowId,256)||!text(raw.windowKindId,256)||raw.windowId!==mount.windowId||raw.windowKindId!==mount.kind||window.surface.instance!==life.instanceId||window.surface.surface!==raw.windowId||!text(window.bodyKey,1024)||!(window.viewState instanceof Uint8Array)||window.viewState.byteLength>MAX_VIEW_BYTES)throw Error("pane-refresh-owner-mismatch");
  return {tag:"pane-refresh",val:{request:{lifetime:{activationGeneration:life.activationGeneration,instanceId:life.instanceId,guestLifetime:life.guestLifetime},transitionSequence:raw.transitionSequence,paneEpoch:raw.paneEpoch,refreshId:raw.refreshId,windowId:raw.windowId,windowKindId:raw.windowKindId},window:{surface:{instance:window.surface.instance,surface:window.surface.surface},bodyKey:window.bodyKey,viewState:window.viewState.slice()}}};
}

/** 🚧 Refuses the proposed event on the shared child poll lane until its guest ABI is connected. */
export function assertPaneRefreshPollAllowed(events:readonly unknown[]):void {
  if(!PANE_REFRESH_POLL_ENABLED&&events.some(value=>!!value&&typeof value==="object"&&"tag" in value&&value.tag==="pane-refresh"))throw Error("pane-refresh-poll-disabled");
}

/** 📮 Sends one exact proposed event through the existing serialized poll lane when explicitly enabled. */
export async function invokePaneRefreshPoll<Child,Result>(lanes:PollPort<Child,Result>,child:Child,request:PaneRefreshRequest,window:unknown,owner:PostEpochPaintOwner,assertCurrent:()=>void,signal:AbortSignal):Promise<Result>{
  if(!PANE_REFRESH_POLL_ENABLED)throw Error("pane-refresh-poll-disabled");
  const current=()=>{signal.throwIfAborted();assertCurrent()};
  current();
  const event=createPaneRefreshEvent(request,window,owner);
  const result=await lanes.invokePoll(child,[event as unknown as BrowserActorChildValue],null,current);
  current();
  return result;
}
