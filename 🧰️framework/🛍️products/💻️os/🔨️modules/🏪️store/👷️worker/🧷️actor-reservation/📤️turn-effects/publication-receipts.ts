import { browserActorActionOwnerMatchesV1, type BrowserActorActionOwnerV1, type BrowserActorActionResultV1, type BrowserActorPublicationReceiptV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { ActorMutationHoldV1 } from "../🛑️mutation-barrier/🟦️.ts";

type Pending = { child: object; owner: BrowserActorActionOwnerV1; client: string; hold: ActorMutationHoldV1; posted: boolean };

/** 📰️ Match one renderer acknowledgement to an exact posted action and its original client. */
export class ActorPublicationReceiptsV1 {
  private readonly pending = new Map<number, Pending>();
  private readonly capacity: number;
  private closed = false;

  constructor(capacity: number) {
    this.capacity = capacity;
  }

  begin(child: object, owner: BrowserActorActionOwnerV1, client: string, hold: ActorMutationHoldV1) {
    if (this.closed || this.pending.size >= this.capacity || this.pending.has(owner.actionSequence)) {
      hold.finish(false);
      return;
    }
    const { scope, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence } = owner;
    this.pending.set(actionSequence, {
      child, client, hold, posted: false,
      owner: { scope: { ...scope }, verifiedSurfaceId, appChannelVersion, activationGeneration, instanceId, surfaceRevision, actionSequence },
    });
  }

  private match(child: object, owner: BrowserActorActionOwnerV1, client: string) {
    const row = this.pending.get(owner.actionSequence);
    return row && row.child === child && row.client === client && browserActorActionOwnerMatchesV1(row.owner, owner) ? row : undefined;
  }

  posted(child: object, result: BrowserActorActionResultV1, client: string) {
    const row = this.match(child, result, client);
    if (!row || row.posted) return;
    if (result.outcome === "rejected") {
      this.pending.delete(result.actionSequence);
      row.hold.finish(false);
    } else row.posted = true;
  }

  receive(child: object, receipt: BrowserActorPublicationReceiptV1 & { readonly clientInstanceId: string }): boolean {
    const row = this.match(child, receipt, receipt.clientInstanceId);
    if (!row?.posted) return false;
    this.pending.delete(receipt.actionSequence);
    row.hold.finish(receipt.status === "applied");
    return true;
  }

  close() {
    this.closed = true;
    for (const row of this.pending.values()) row.hold.finish(false);
    this.pending.clear();
  }
}
