import type { ArtifactState } from "../🧾️document-state/🟦️.ts";
import type { DocumentBrowserActorReservation } from "../🧷️actor-reservation/🟦️.ts";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS } from "@semio-tech/framework-replication";

type Reservation = Pick<DocumentBrowserActorReservation, "trackLegacySend" | "invalidateMutationPreparation">;
type Pending = { readonly promise: Promise<void>; readonly client: string; readonly confirmed: () => boolean; readonly attached: WeakSet<object> };
export const TRACKED_LEGACY_SEND_MAXIMUM_V1 = DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages;

/** 🧷️ Transfers unsettled work into a newly admitted actor's mutation barrier. */
export class TrackedWorkerTurnsV1 {
  private readonly pending = new WeakMap<ArtifactState, Set<Pending>>();
  private readonly failed = new WeakSet<ArtifactState>();

  run(state: ArtifactState, client: string, work: () => Promise<void>, maximum: number = TRACKED_LEGACY_SEND_MAXIMUM_V1, confirmed: () => boolean = () => true): Promise<void> {
    return this.adopt(state, client, Promise.resolve().then(work), maximum, confirmed);
  }

  adopt(state: ArtifactState, client: string, promise: Promise<void>, maximum: number = TRACKED_LEGACY_SEND_MAXIMUM_V1, confirmed: () => boolean = () => true): Promise<void> {
    const turns = this.pending.get(state) ?? new Set<Pending>();
    this.pending.set(state, turns);
    if ([...turns].some(turn => turn.promise === promise && turn.client === client)) return promise;
    if (!Number.isSafeInteger(maximum) || maximum < 1 || turns.size >= maximum) {
      this.failed.add(state);
      state.browserActorReservation?.invalidateMutationPreparation();
      return promise;
    }
    const turn: Pending = { promise, client, confirmed, attached: new WeakSet() };
    turns.add(turn);
    const verified = () => { try { return confirmed(); } catch { return false; } };
    promise.then(() => { turns.delete(turn); if (!verified()) this.failed.add(state); }, () => { turns.delete(turn); this.failed.add(state); });
    if (state.browserActorReservation) this.attach(state, turn, state.browserActorReservation);
    return promise;
  }

  transfer(state: ArtifactState, owner: Reservation): void {
    if (this.failed.has(state)) owner.invalidateMutationPreparation();
    for (const turn of this.pending.get(state) ?? []) this.attach(state, turn, owner);
  }

  private attach(state: ArtifactState, turn: Pending, owner: Reservation): void {
    if (turn.attached.has(owner)) return;
    turn.attached.add(owner);
    void owner.trackLegacySend(() => turn.promise, () => !state.closed && state.openClientInstanceId === turn.client && state.browserActorReservation === owner && turn.confirmed()).catch(() => {});
  }
}

const sends = new TrackedWorkerTurnsV1();
/** 📬️ Keeps an exact-client send visible to the current or next actor reservation. */
export const trackLegacySendV1 = (state: ArtifactState, client: string, work: () => Promise<void>, maximum?: number, confirmed?: () => boolean) => sends.run(state, client, work, maximum, confirmed);
/** 🪪️ Adopts sends that began before the reservation existed. */
export const transferTrackedLegacySendsV1 = (state: ArtifactState, owner: Reservation) => sends.transfer(state, owner);
