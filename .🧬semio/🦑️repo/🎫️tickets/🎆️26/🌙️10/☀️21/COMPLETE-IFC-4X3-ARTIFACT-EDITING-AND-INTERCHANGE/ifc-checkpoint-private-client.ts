import { parseBrowserDocumentQueryOwner, sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
import { parseCheckpointOwnerWireV1 } from "./ifc-checkpoint-owner-wire";
import { correlateCheckpointObservationV1 } from "./ifc-checkpoint-full-frontier";

type Correlation = Parameters<typeof correlateCheckpointObservationV1>[0];
type Snapshot = {owner:BrowserDocumentQueryOwner; actor:object; lease:object; live:boolean; remoteLive:boolean; pendingBatches:number; outbox:number; pendingMutations:number; frontier:WireFrontierSummary};
type Captured = Pick<Correlation,"selection"|"pair"|"fresh">;
type Result = {kind:"checkpoint-result";owner:BrowserDocumentQueryOwner;sequence:number;outcome:"answered";evidence:ReturnType<typeof correlateCheckpointObservationV1>};

/** 🧷 Holds fixture-backed observation requests within one client incarnation. */
export class CheckpointPrivateClientV1 {
  private readonly owner:BrowserDocumentQueryOwner;
  private readonly pending=new Map<number,{controller:AbortController;timer:ReturnType<typeof setTimeout>}>();
  private lastSequence=0;
  private closed=false;
  constructor(owner:BrowserDocumentQueryOwner,private readonly snapshot:()=>Snapshot|null,private readonly capture:(signal:AbortSignal)=>Promise<Captured>,private readonly post:(result:Result)=>void) {
    this.owner=parseBrowserDocumentQueryOwner(owner);
  }
  observe(value:unknown):void {
    let request:ReturnType<typeof parseCheckpointOwnerWireV1>;
    try {request=parseCheckpointOwnerWireV1(value);} catch {return;}
    if(request.kind!=="checkpoint-observe" || this.closed || !sameBrowserDocumentQuery(this.owner,request.owner) || request.sequence<=this.lastSequence || this.pending.size>=16) return;
    let initial:Snapshot|null;
    try {initial=this.snapshot();} catch {return;}
    if(!initial || !this.admitted(initial) || !initial.actor || !initial.lease) return;
    const actor=initial.actor, lease=initial.lease, frontier=structuredClone(initial.frontier);
    this.lastSequence=request.sequence;
    const controller=new AbortController();
    const timer=setTimeout(()=>{this.pending.delete(request.sequence);controller.abort();},30_000);
    this.pending.set(request.sequence,{controller,timer});
    const current=()=>{
      if(this.closed || controller.signal.aborted || this.pending.get(request.sequence)?.controller!==controller) return false;
      try {const now=this.snapshot();return !!now && this.admitted(now) && now.actor===actor && now.lease===lease && sameOriginalFrontier(frontier,now.frontier);} catch {return false;}
    };
    void (async()=>{
      try {
        const captured=await this.capture(controller.signal);
        if(!current())return;
        const evidence=correlateCheckpointObservationV1({owner:this.owner,currentOwner:request.owner,frontier,selection:captured.selection,pair:captured.pair,fresh:captured.fresh,quiescent:true,cancelled:controller.signal.aborted});
        if(current())this.post({kind:"checkpoint-result",owner:this.owner,sequence:request.sequence,outcome:"answered",evidence});
      } catch {} finally {clearTimeout(timer);if(this.pending.get(request.sequence)?.controller===controller)this.pending.delete(request.sequence);}
    })();
  }
  cancel(value:unknown):void {
    let request:ReturnType<typeof parseCheckpointOwnerWireV1>;
    try {request=parseCheckpointOwnerWireV1(value);} catch {return;}
    if(request.kind!=="checkpoint-cancel" || !sameBrowserDocumentQuery(this.owner,request.owner))return;
    const operation=this.pending.get(request.sequence);
    if(operation){this.pending.delete(request.sequence);clearTimeout(operation.timer);operation.controller.abort();}
  }
  retire():void {this.closed=true;for(const operation of this.pending.values()){clearTimeout(operation.timer);operation.controller.abort();}this.pending.clear();}
  private admitted(state:Snapshot):boolean {
    return sameBrowserDocumentQuery(this.owner,state.owner) && state.live && state.remoteLive && state.pendingBatches===0 && state.outbox===0 && state.pendingMutations===0 && state.frontier?.document_id===this.owner.documentId && Number.isSafeInteger(state.frontier.head_edit_ordinal) && state.frontier.head_edit_ordinal>=0 && typeof state.frontier.head_edit_id==="string" && state.frontier.head_edit_id.length>0 && new TextEncoder().encode(state.frontier.head_edit_id).length<=256 && Number.isSafeInteger(state.frontier.last_commit_seq) && state.frontier.last_commit_seq>=0 && Array.isArray(state.frontier.chain_hash) && state.frontier.chain_hash.length===32 && state.frontier.chain_hash.every(x=>Number.isInteger(x)&&x>=0&&x<=255);
  }
}
