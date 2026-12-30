import { browserActorActionOwnerMatchesV1, type BrowserActorActionOwnerV1, type BrowserActorActionResultV1, type BrowserActorPublicationReceiptV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ActorMutationHoldV1 } from "../🛑️mutation-barrier/🟦️.ts";

type Pending = { child: object; owner: BrowserActorActionOwnerV1; client: string; hold: ActorMutationHoldV1; posted: boolean; deadline: number };
type Clock = Readonly<{ now: () => number; after: (callback: () => void, delayMs: number) => () => void }>;
export const ACTOR_PUBLICATION_RECEIPT_TIMEOUT_MS_V1 = 30_000;
const clock: Clock = { now: () => performance.now(), after: (callback, delayMs) => { const timer = setTimeout(callback, delayMs); return () => clearTimeout(timer); } };

/** 📰️ Match one renderer acknowledgement to an exact posted action and its original client. */
export class ActorPublicationReceiptsV1 {
  private readonly pending = new Map<number, Pending>();
  private readonly capacity: number;
  private readonly clock: Clock;
  private closed = false;
  private cancelTimer: (() => void) | undefined;
  private timerDeadline: number | undefined;
  private timerGeneration = 0;

  constructor(capacity: number, clockOverride: Clock = clock) {
    this.capacity = capacity;
    this.clock = clockOverride;
  }

  private cancel(): void {
    this.timerGeneration++;
    this.cancelTimer?.();
    this.cancelTimer = undefined;
    this.timerDeadline = undefined;
  }

  private expire(): void {
    const now = this.clock.now();
    for (const [sequence, row] of this.pending) if (now >= row.deadline) {
      this.pending.delete(sequence);
      row.hold.finish(false);
    }
    this.schedule(now);
  }

  private schedule(now: number): void {
    let earliest = Infinity;
    for (const row of this.pending.values()) earliest = Math.min(earliest, row.deadline);
    if (this.timerDeadline === earliest) return;
    this.cancel();
    if (this.closed || earliest === Infinity) return;
    const generation = this.timerGeneration;
    this.timerDeadline = earliest;
    this.cancelTimer = this.clock.after(() => {
      if (this.closed || generation !== this.timerGeneration) return;
      this.cancelTimer = undefined;
      this.timerDeadline = undefined;
      this.expire();
    }, Math.max(0, earliest - now));
  }

  begin(child: object, owner: BrowserActorActionOwnerV1, client: string, hold: ActorMutationHoldV1) {
    this.expire();
    if (this.closed || this.pending.size >= this.capacity || this.pending.has(owner.actionSequence)) {
      hold.finish(false);
      return;
    }
    const { scope, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence } = owner;
    this.pending.set(actionSequence, {
      child, client, hold, posted: false, deadline: this.clock.now() + ACTOR_PUBLICATION_RECEIPT_TIMEOUT_MS_V1,
      owner: { scope: { ...scope }, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence },
    });
    this.schedule(this.clock.now());
  }

  private match(child: object, owner: BrowserActorActionOwnerV1, client: string) {
    const row = this.pending.get(owner.actionSequence);
    return row && row.child === child && row.client === client && browserActorActionOwnerMatchesV1(row.owner, owner) ? row : undefined;
  }

  posted(child: object, result: BrowserActorActionResultV1, client: string) {
    this.expire();
    const row = this.match(child, result, client);
    if (!row || row.posted) return;
    if (result.outcome === "rejected") {
      this.pending.delete(result.actionSequence);
      row.hold.finish(false);
      this.schedule(this.clock.now());
    } else row.posted = true;
  }

  receive(child: object, receipt: BrowserActorPublicationReceiptV1 & { readonly clientInstanceId: string }): boolean {
    this.expire();
    const row = this.match(child, receipt, receipt.clientInstanceId);
    if (!row?.posted) return false;
    this.pending.delete(receipt.actionSequence);
    row.hold.finish(receipt.status === "applied");
    this.schedule(this.clock.now());
    return true;
  }

  close() {
    this.closed = true;
    this.cancel();
    const rows = [...this.pending.values()];
    this.pending.clear();
    for (const row of rows) row.hold.finish(false);
  }
}
