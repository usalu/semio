import { artifacts, type ArtifactState } from "../🧾️document-state/🟦️.ts";
import type { DocumentBrowserActorReservation } from "../🧷️actor-reservation/🟦️.ts";

type PendingSend = { readonly client: string; readonly settled: Promise<boolean>; readonly owners: WeakSet<object> };
const pending = new WeakMap<ArtifactState, Set<PendingSend>>();
const overflowed = new WeakSet<ArtifactState>();
const unconfirmed = new WeakSet<ArtifactState>();
function invalidate(state: ArtifactState): void { unconfirmed.add(state); state.browserActorReservation?.invalidateMutationPreparation(); }
export const TRACKED_LEGACY_SEND_MAXIMUM_V1 = 4_096;
function enroll(state: ArtifactState, actor: DocumentBrowserActorReservation, send: PendingSend): void {
  if (send.owners.has(actor)) return;
  send.owners.add(actor);
  if (state.openClientInstanceId !== send.client) actor.invalidateMutationPreparation();
  const current = (): boolean => !state.closed && !state.docAbort.signal.aborted && artifacts.get(state.runtimeKey) === state
    && state.openClientInstanceId === send.client && state.browserActorReservation === actor;
  void actor.trackLegacySend(async () => { if (!await send.settled) throw Error("legacy-send.unconfirmed"); }, current).catch(() => {});
}

/** 🪪️ Transfers already admitted sends to the newly attached exact reservation. */
export function transferTrackedLegacySendsV1(state: ArtifactState, actor: DocumentBrowserActorReservation): void {
  if (overflowed.has(state) || unconfirmed.has(state)) actor.invalidateMutationPreparation();
  for (const send of pending.get(state) ?? []) enroll(state, actor, send);
}

/** 📬️ Retains one accepted legacy handler until settlement, including across actor attachment. */
export function trackLegacySendV1(state: ArtifactState, client: string, work: () => Promise<void>, maximum = TRACKED_LEGACY_SEND_MAXIMUM_V1, confirmed?: () => boolean): Promise<void> {
  if (!Number.isSafeInteger(maximum) || maximum < 1 || maximum > TRACKED_LEGACY_SEND_MAXIMUM_V1) throw Error("legacy-send.invalid-capacity");
  let sends = pending.get(state);
  if (!sends) { sends = new Set(); pending.set(state, sends); }
  const actor = state.browserActorReservation;
  if (sends.size >= maximum) {
    overflowed.add(state);
    actor?.invalidateMutationPreparation();
    try { return Promise.resolve(work()); } catch (error) { return Promise.reject(error); }
  }
  const result = Promise.withResolvers<boolean>(), item: PendingSend = { client, settled: result.promise, owners: new WeakSet() };
  sends.add(item);
  if (actor !== null && actor !== undefined) enroll(state, actor, item);
  let operation: Promise<void>;
  try { operation = work(); } catch (error) { sends.delete(item); invalidate(state); result.resolve(false); return Promise.reject(error); }
  return operation.then(() => { sends!.delete(item); let ok = true; try { ok = confirmed?.() ?? true; } catch { ok = false; } if (!ok) invalidate(state); result.resolve(ok); }, error => { sends!.delete(item); invalidate(state); result.resolve(false); throw error; });
}
