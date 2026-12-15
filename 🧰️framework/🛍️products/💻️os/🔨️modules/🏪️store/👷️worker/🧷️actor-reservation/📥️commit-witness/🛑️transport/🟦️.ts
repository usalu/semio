import { decodeWitnessPageAckV1 } from "@semio-tech/framework-actor/wire-turn";
import { WorkerWitnessAckControlV1 } from "../✅️ack-control/🟦️.ts";
import {decodeWitnessAbandonAccepted,decodeWitnessAbandonRequest,decodeWitnessAbandonRelease,decodeWitnessAbandonResponse,decodeWitnessAbandonSettled,type WitnessAbandonAction} from "@semio-tech/framework-actor/wire-turn";
import type {BrowserActorActionOwnerV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import type {BrowserActorChildValue} from "@semio-tech/framework-plugin/browser-bundle/child";
import type {DocumentBrowserActorChild} from "../../../🧩️actor-wire-helpers/🟦️.ts";
import type {ReservationHub} from "../../🧩️hub/🟦️.ts";
import type {ReservationSession} from "../../🗃️state/🟦️.ts";

declare module "../../🧩️hub/🟦️.ts" { interface ReservationCollaborators { witnessTransport:ReservationWitnessControlTransport } }
/** 🛑️ Drives one negotiated guest-control crossing without claiming unobserved settlement. */
export class ReservationWitnessControlTransport {
 private readonly session:ReservationSession;
 private ackControl:WorkerWitnessAckControlV1|null=null;
 private readonly hub:ReservationHub;
 constructor(hub:ReservationHub){this.hub=hub;this.session=hub.session;this.session.abort.signal.addEventListener("abort",()=>this.ackControl?.close(),{once:true});}
 private current(child:DocumentBrowserActorChild,client:string):boolean{if(this.session.closed||this.session.abort.signal.aborted||this.session.child!==child||this.session.artifact.openClientInstanceId!==client)return false;try{this.session.lease.assertBrowserActorCurrent();this.hub.backbone.assertDocumentOwnerCurrent();return this.session.lease.browserActorCommitWitnessNegotiated(child);}catch{return false;}}
 async step(owner:BrowserActorActionOwnerV1,child:DocumentBrowserActorChild,action:WitnessAbandonAction){
  const client=this.session.artifact.openClientInstanceId;if(!this.current(child,client)||!this.session.witnessRetirementIdentity(owner,child))return null;
  return await this.hub.lanes.enqueueTurn(async()=>{const assertCurrent=()=>{if(!this.current(child,client))throw Error("worker witness control: retired owner");};assertCurrent();if(!this.session.witnessRetirementIdentity(owner,child))return null;const control=this.session.witnessControl();const bytes=control.acceptance(owner,child,action)??control.retry(owner,child,action)??control.begin(owner,child,action);if(!bytes)return null;
   const request=decodeWitnessAbandonRequest(bytes),accepted=decodeWitnessAbandonAccepted(bytes),sent=request??accepted;if(!sent)throw Error("worker witness control: invalid issued frame");const observed:{outcome:ReturnType<typeof control.settleFromGuest>}={outcome:null};
   const event={tag:"message",val:{source:{tag:"shell",val:sent.key.receiver},payload:bytes}} as unknown as BrowserActorChildValue;
   const result=await this.hub.lanes.invokePoll(child,[event],null,assertCurrent);
   await this.hub.patches.driveTurnResult(result,child,assertCurrent,null,payload=>{if(decodeWitnessAbandonResponse(payload)){if(!control.receive(child,payload))throw Error("worker witness control: foreign response");return true;}if(decodeWitnessAbandonSettled(payload)){const settled=control.settleFromGuest(child,payload);if(!settled)throw Error("worker witness control: foreign settlement");if(settled.key.requestId===sent.key.requestId)observed.outcome=settled;return true;}return false;});assertCurrent();return observed.outcome;
  });
 }
 /** ♻️ Makes one best-effort exact scalar release; a send is not a retirement receipt. */
 async release(child:DocumentBrowserActorChild):Promise<boolean>{const client=this.session.artifact.openClientInstanceId;if(!this.current(child,client))return false;return await this.hub.lanes.enqueueTurn(async()=>{const assertCurrent=()=>{if(!this.current(child,client))throw Error("worker witness control: retired owner");};assertCurrent();const control=this.session.witnessControl(),bytes=control.release(child);if(!bytes)return false;const release=decodeWitnessAbandonRelease(bytes);if(!release)throw Error("worker witness control: invalid release");const event={tag:"message",val:{source:{tag:"shell",val:release.key.receiver},payload:bytes}} as unknown as BrowserActorChildValue;const result=await this.hub.lanes.invokePoll(child,[event],null,assertCurrent);await this.hub.patches.driveTurnResult(result,child,assertCurrent,null,payload=>{if(decodeWitnessAbandonResponse(payload)){if(!control.receive(child,payload))throw Error("worker witness control: foreign response");return true;}if(decodeWitnessAbandonSettled(payload)){if(!control.settleFromGuest(child,payload))throw Error("worker witness control: foreign settlement");return true;}return false;});assertCurrent();return true;});}

 pageDeliveryCurrent(child: DocumentBrowserActorChild): boolean {
  return this.current(child, this.session.artifact.openClientInstanceId);
 }

 /** ✅️ Drives one positive page receipt crossing on the negotiated actor turn. */
 async acknowledgePage(owner: BrowserActorActionOwnerV1, child: DocumentBrowserActorChild) {
  const client = this.session.artifact.openClientInstanceId;
  if (!this.current(child, client)) return null;
  return await this.hub.lanes.enqueueTurn(async () => {
   this.assertAckOwner(child, client);
   if (!this.session.witnessReceivers().pendingIdentity(owner, child)) return null;
   const control = this.ackControl ??= new WorkerWitnessAckControlV1(
    this.session.witnessReceivers(),
    (candidate, openClient) => this.current(candidate as DocumentBrowserActorChild, openClient),
    async (action, candidate, birth, token) => {
     if (!this.current(child, client) || candidate !== child) return false;
     const escrow = this.session.witnessEscrow(), held = escrow.peek(action, child);
     if (!held || token.operation.toString() !== birth.operationId || held.token.receiver !== token.receiver ||
         held.token.operation !== token.operation || held.token.generation !== token.generation ||
         held.token.sequence !== token.sequence || held.token.attempt !== token.attempt) return false;
     return await escrow.acknowledge(action, child, async () => this.current(child, client));
    },
   );
   const bytes = control.acceptance(owner, child, client) ?? control.retry(owner, child, client) ?? control.begin(owner, child, client);
   return bytes ? await this.crossPageReceipt(owner, child, client, control, bytes) : null;
  });
 }

 /** ♻️ Returns the guest's exact receipt after the observed settlement. */
 async releasePageReceipt(owner: BrowserActorActionOwnerV1, child: DocumentBrowserActorChild): Promise<boolean> {
  const client = this.session.artifact.openClientInstanceId;
  if (!this.current(child, client)) return false;
  return await this.hub.lanes.enqueueTurn(async () => {
   this.assertAckOwner(child, client);
   const control = this.ackControl, bytes = control?.release(owner, child, client);
   if (!control || !bytes) return false;
   await this.crossPageReceipt(owner, child, client, control, bytes);
   return true;
  });
 }

 cancelPageReceipt(owner: BrowserActorActionOwnerV1): void {
  const child = this.session.child;
  if (child) this.ackControl?.cancel(owner, child, this.session.artifact.openClientInstanceId);
 }

 private assertAckOwner(child: DocumentBrowserActorChild, client: string): void {
  if (!this.current(child, client)) throw Error("worker witness ACK: retired owner");
 }

 private async crossPageReceipt(owner: BrowserActorActionOwnerV1, child: DocumentBrowserActorChild, client: string, control: WorkerWitnessAckControlV1, bytes: Uint8Array) {
  const sent = decodeWitnessPageAckV1(bytes);
  if (!sent) throw Error("worker witness ACK: invalid issued frame");
  const assertCurrent = () => this.assertAckOwner(child, client);
  const event = { tag: "message", val: { source: { tag: "shell", val: sent.receiver }, payload: bytes } } as BrowserActorChildValue;
  const result = await this.hub.lanes.invokePoll(child, [event], null, assertCurrent);
  const observed: { settled: Uint8Array | null } = { settled: null };
  await this.hub.patches.driveTurnResult(result, child, assertCurrent, null, payload => {
   const frame = decodeWitnessPageAckV1(payload);
   if (!frame) return false;
   assertCurrent();
   if (frame.phase === "result" && control.receive(child, client, payload)) return true;
   if (frame.phase !== "settled" || observed.settled !== null) throw Error("worker witness ACK: foreign response");
   observed.settled = payload.slice();
   return true;
  });
  assertCurrent();
  if (!observed.settled) return null;
  const settled = await control.settle(owner, child, client, observed.settled);
  if (!settled) throw Error("worker witness ACK: foreign settlement");
  return settled;
 }
}
