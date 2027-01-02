import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import type { PaneRefreshPatchObserver } from "../🩹️ui-patch-reconciliation/🟦️.ts";
import type { PaneLifecycleFact, PaneLifecycleTerminal } from "../🗃️state/pane-lifecycle-settlement.ts";
import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

export type BoundPaneLifecycleOwner<Child> = Readonly<{child:Child;scope:Readonly<{spaceId:string;documentId:string}>;clientInstanceId:string;activationGeneration:string;instanceId:number;lifetime:PaneLifecycleFact["lifetime"];mount:MountTransition}>;
type Lanes<Child> = Readonly<{enqueueTurn:<T>(work:()=>Promise<T>)=>Promise<T>;invokePoll:(child:Child,events:BrowserActorChildValue[],cold:BrowserActorChildValue|null,assertCurrent:()=>void)=>Promise<BrowserActorChildValue>}>;
type Patches<Child> = Readonly<{driveTurnResult:(value:BrowserActorChildValue,child:Child,assertCurrent:()=>void,publication:null,reply:undefined,ingress:undefined,observer:PaneRefreshPatchObserver)=>Promise<number>}>;
const PANE_LIFECYCLE_POLL_ENABLED = false;
const MAX_U64=0xffffffffffffffffn,MAX_SAFE=BigInt(Number.MAX_SAFE_INTEGER);
const shape=(v:unknown,keys:string[]):v is Record<string,any>=>!!v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
const number=(v:unknown,max:bigint):v is bigint=>typeof v==="bigint"&&v>0n&&v<=max;
const text=(v:unknown,max:number):v is string=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).length<=max;
const sameLife=(a:any,b:any)=>a.activationGeneration===b.activationGeneration&&a.instanceId===b.instanceId&&a.guestLifetime===b.guestLifetime;
const sameFact=(a:PaneLifecycleFact,b:PaneLifecycleFact)=>sameLife(a.lifetime,b.lifetime)&&a.transitionSequence===b.transitionSequence&&a.paneEpoch===b.paneEpoch&&a.windowId===b.windowId&&a.windowKindId===b.windowKindId&&a.kind===b.kind;
const sameMount=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;
function exactFact(raw:unknown,expected:PaneLifecycleFact):boolean{
 if(!shape(raw,["lifetime","transitionSequence","paneEpoch","windowId","windowKindId","kind"])||!shape(raw.lifetime,["activationGeneration","instanceId","guestLifetime"]))return false;
 return sameFact(raw as PaneLifecycleFact,expected);
}

/** 🪪 Reads a proposed guest terminal only when it exactly echoes the issued lifecycle fact. */
export function readPaneLifecycleTerminal(raw:unknown,expected:PaneLifecycleFact):PaneLifecycleTerminal|null {
 if(!raw||typeof raw!=="object"||Array.isArray(raw))throw Error("pane-lifecycle-invalid-turn");
 const result=raw as Record<string,any>;let outcome=result.paneLifecycleOutcome;
 if(outcome===undefined||outcome===null)return null;
 if(shape(outcome,["tag"])&&outcome.tag==="none")return null;
 if(shape(outcome,["tag","val"])&&outcome.tag==="some")outcome=outcome.val;
 if(!shape(outcome,["tag","val"])||!exactFact(outcome.val,expected))throw Error("pane-lifecycle-terminal-mismatch");
 if(outcome.tag==="pending")return null;
 if((outcome.tag!=="applied"&&outcome.tag!=="rejected")||(result.status?.tag!=="idle"&&result.status?.tag!=="checkpoint-ready"))throw Error("pane-lifecycle-terminal-mismatch");
 return {input:expected,outcome:outcome.tag};
}

/** 🚧 Keeps lifecycle events out of the shared poll lane while the guest ABI is disabled. */
export function assertPaneLifecyclePollAllowed(events:readonly unknown[]):void {
 if(!PANE_LIFECYCLE_POLL_ENABLED&&events.some(value=>!!value&&typeof value==="object"&&"tag" in value&&value.tag==="pane-poll-lifecycle"))throw Error("pane-lifecycle-poll-disabled");
}

/** 🧷 Binds one exact Worker-owned pane transition to a serialized proposed guest poll. */
export function bindPaneLifecyclePoll<Child extends object>(raw:BoundPaneLifecycleOwner<Child>,transition:MountTransition,lanes:Lanes<Child>,patches:Patches<Child>,assertBound:(owner:BoundPaneLifecycleOwner<Child>,transition:MountTransition)=>void):Readonly<{input:PaneLifecycleFact;run:(child:Child,input:PaneLifecycleFact,signal:AbortSignal)=>Promise<PaneLifecycleTerminal>}> {
 if(!shape(raw,["child","scope","clientInstanceId","activationGeneration","instanceId","lifetime","mount"])||!raw.child||typeof raw.child!=="object"||Array.isArray(raw.child)||!shape(raw.scope,["spaceId","documentId"])||!shape(raw.lifetime,["activationGeneration","instanceId","guestLifetime"])||!shape(raw.mount,["session","sequence","type","windowId","kind","incarnation"])||!shape(transition,["session","sequence","type","windowId","kind","incarnation"]))throw Error("pane-lifecycle-invalid-owner");
 const life=raw.lifetime,mount=raw.mount;
 if(!text(raw.scope.spaceId,512)||!text(raw.scope.documentId,512)||!text(raw.clientInstanceId,128)||!number(life.activationGeneration,MAX_U64)||!number(life.guestLifetime,MAX_U64)||!Number.isInteger(life.instanceId)||life.instanceId<0||life.instanceId>0xffffffff||raw.instanceId!==life.instanceId||raw.activationGeneration!==life.activationGeneration.toString()||mount.type!=="mount"||!Number.isSafeInteger(mount.sequence)||mount.sequence<1||!text(mount.session,128)||!text(mount.incarnation,128)||!text(mount.windowId,256)||!text(mount.kind,256))throw Error("pane-lifecycle-invalid-owner");
 const isMount=transition.type==="mount"&&sameMount(mount,transition);
 const isClose=transition.type==="close"&&Number.isSafeInteger(transition.sequence)&&BigInt(mount.sequence)<MAX_SAFE&&transition.sequence===mount.sequence+1&&transition.session===mount.session&&transition.windowId===mount.windowId&&transition.kind===mount.kind&&transition.incarnation===mount.incarnation;
 if(!isMount&&!isClose)throw Error("pane-lifecycle-transition-mismatch");
 const owner=Object.freeze({...raw,scope:Object.freeze({...raw.scope}),lifetime:Object.freeze({...life}),mount:Object.freeze({...mount})}),selected=Object.freeze({...transition});
 assertBound(owner,selected);
 const input:PaneLifecycleFact=Object.freeze({lifetime:owner.lifetime,transitionSequence:BigInt(selected.sequence),paneEpoch:BigInt(mount.sequence),windowId:mount.windowId,windowKindId:mount.kind,kind:isMount?"committed-mount":"retired"});
 return {input,run:async(child,actual,signal)=>{
  if(!PANE_LIFECYCLE_POLL_ENABLED)throw Error("pane-lifecycle-poll-disabled");
  if(child!==owner.child||!exactFact(actual,input))throw Error("pane-lifecycle-owner-mismatch");
  const check=()=>{signal.throwIfAborted();assertBound(owner,selected)};
  check();
  return lanes.enqueueTurn(async()=>{
   check();
   const event={tag:"pane-poll-lifecycle",val:input} as unknown as BrowserActorChildValue;
   const result=await lanes.invokePoll(child,[event],null,check);
   let terminal:PaneLifecycleTerminal|null=null;
   const observer:PaneRefreshPatchObserver={offer:()=>{},feedback:()=>{},settled:value=>{terminal=readPaneLifecycleTerminal(value,input)}};
   const mutations=await patches.driveTurnResult(result,child,check,null,undefined,undefined,observer);
   check();
   if(mutations!==0)throw Error("pane-lifecycle-mutated-document");
   if(terminal===null)throw Error("pane-lifecycle-terminal-unavailable");
   return terminal;
  });
 }};
}
