import { PaneLifecycleSettlement, type PaneLifecycleFact, type PaneLifecycleTerminal } from "./pane-lifecycle-settlement.ts";
import { bindPaneLifecyclePoll } from "../🛤️poll-lanes/pane-lifecycle.ts";
import type { ReservationSession } from "./🟦️.ts";
import type { ReservationPollLanes } from "../🛤️poll-lanes/🟦️.ts";
import type { ReservationUiPatches } from "../🩹️ui-patch-reconciliation/🟦️.ts";
import type { DocumentBrowserActorChild } from "../../🧩️actor-wire-helpers/🟦️.ts";
import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

type Port=Readonly<{input:PaneLifecycleFact;run:(child:DocumentBrowserActorChild,input:PaneLifecycleFact,signal:AbortSignal)=>Promise<PaneLifecycleTerminal>}>;
type Entry={child:DocumentBrowserActorChild;mount:MountTransition;transition:MountTransition;port:Port;current:()=>void;promise:Promise<void>};
const key=(input:PaneLifecycleFact)=>JSON.stringify([input.lifetime.activationGeneration.toString(),input.lifetime.instanceId,input.lifetime.guestLifetime.toString(),input.transitionSequence.toString(),input.paneEpoch.toString(),input.windowId,input.windowKindId,input.kind]);
const same=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;

/** 🧷 Binds pending Worker mount custody to the serialized guest lifecycle port. */
export class WorkerPaneLifecycleOwner {
  private readonly pending=new Map<string,Entry>();
  private settlement:PaneLifecycleSettlement|null=null;
  private child:DocumentBrowserActorChild|null=null;
  private lifetime:object|null=null;
  private closed=false;
  constructor(private readonly session:ReservationSession,private readonly lanes:ReservationPollLanes,private readonly patches:ReservationUiPatches,private readonly drain:(child:DocumentBrowserActorChild,input:PaneLifecycleFact,signal:AbortSignal)=>Promise<void>){
    session.abort.signal.addEventListener("abort",()=>this.close(),{once:true});
    if(session.abort.signal.aborted)this.close();
  }
  async transition(child:DocumentBrowserActorChild,mount:MountTransition,transition:MountTransition):Promise<void>{
    if(this.closed)throw Error("pane-lifecycle-owner-retired");
    const captured=this.session.capturePaneLifecycleOwner(child,mount,transition);
    const port=bindPaneLifecyclePoll(captured.owner,transition,this.lanes,this.patches,()=>captured.assertCurrent());
    const id=key(port.input),existing=this.pending.get(id);
    if(existing){
      if(existing.child!==child||!same(existing.mount,mount)||!same(existing.transition,transition))throw Error("pane-lifecycle-owner-conflict");
      return existing.promise;
    }
    if(this.pending.size>=4096)throw Error("pane-lifecycle-owner-capacity");
    if(this.settlement===null){
      this.child=child;this.lifetime=captured.lifetime;
      this.settlement=new PaneLifecycleSettlement(child,(owner,input)=>this.current(owner,input),async(owner,input,signal)=>{
        const entry=this.pending.get(key(input));
        if(!entry||entry.child!==owner)throw Error("pane-lifecycle-owner-retired");
        entry.current();
        return entry.port.run(child,input,signal);
      },async(owner,input,signal)=>{
        const entry=this.pending.get(key(input));
        if(!entry||entry.child!==owner)throw Error("pane-lifecycle-owner-retired");
        entry.current();
        await this.drain(child,input,signal);
        entry.current();
      });
    }
    if(this.child!==child||this.lifetime!==captured.lifetime)throw Error("pane-lifecycle-owner-retired");
    const entry:Entry={child,mount:{...mount},transition:{...transition},port,current:captured.assertCurrent,promise:undefined as unknown as Promise<void>};
    this.pending.set(id,entry);
    entry.promise=this.settlement.settle(child,port.input).finally(()=>{if(this.pending.get(id)===entry)this.pending.delete(id)});
    return entry.promise;
  }
  close():void {
    if(this.closed)return;
    this.closed=true;
    this.settlement?.close();
    this.pending.clear();
  }
  private current(child:object,input:PaneLifecycleFact):boolean {
    const entry=this.pending.get(key(input));
    if(this.closed||!entry||entry.child!==child)return false;
    try{entry.current();return true}catch{return false}
  }
}
