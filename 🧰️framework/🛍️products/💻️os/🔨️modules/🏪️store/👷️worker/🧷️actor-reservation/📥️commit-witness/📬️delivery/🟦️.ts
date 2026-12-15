import type { ReservationSession } from "../../🗃️state/🟦️.ts";
import type { ReservationWitnessControlTransport } from "../🛑️transport/🟦️.ts";

/** 📬️ Offers and retires witness pages off the active actor turn. */
export class WitnessPageDelivery {
 private timer: ReturnType<typeof setTimeout> | null = null;
 private busy = false;

 private readonly session: ReservationSession;private readonly transport: ReservationWitnessControlTransport;
 constructor(session: ReservationSession, transport: ReservationWitnessControlTransport) {
  this.session = session;
  this.transport = transport;
  session.abort.signal.addEventListener("abort", () => {
   if (this.timer !== null) clearTimeout(this.timer);
   this.timer = null;
  }, { once: true });
 }

 wake(): void {
  if (this.busy || this.timer !== null || this.session.abort.signal.aborted) return;
  const child = this.session.child;
  if (!child || !this.transport.pageDeliveryCurrent(child) || !this.session.nextWitnessDelivery(child)) return;
  this.timer = setTimeout(() => {
   this.timer = null;
   void this.deliver();
  }, 0);
 }

 private async deliver(): Promise<void> {
  const child = this.session.child;
  if (!child || !this.transport.pageDeliveryCurrent(child)) return;
  const entry = this.session.nextWitnessDelivery(child);
  if (!entry) return;
  const { owner, birth, page, terminal } = entry;
  this.busy = true;
  try {
   if (!await this.session.offerWitnessPage(owner, child, birth, page, terminal)) {
    this.session.cancelWitnessReceiver(owner);
    return;
   }
   for (let attempt = 0; attempt < 16 && this.transport.pageDeliveryCurrent(child); attempt++) {
    const settled = await this.transport.acknowledgePage(owner, child);
    if (settled) {
     if (!await this.transport.releasePageReceipt(owner, child)) throw Error("worker witness ACK: release unavailable");
     if (settled.outcome !== "applied") this.session.cancelWitnessReceiver(owner);
     return;
    }
    await new Promise<void>(resolve => setTimeout(resolve, 25));
   }
   this.session.cancelWitnessReceiver(owner);
  } catch {
   if (this.transport.pageDeliveryCurrent(child) && !this.session.witnessRetirementIdentity(owner, child)) this.session.retire();
  } finally {
   this.busy = false;
   this.wake();
  }
 }
}
