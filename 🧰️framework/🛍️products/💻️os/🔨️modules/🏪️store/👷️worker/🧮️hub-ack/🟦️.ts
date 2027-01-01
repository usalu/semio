import { trackLegacySendV1, TRACKED_LEGACY_SEND_MAXIMUM_V1 } from "../📬️tracked-legacy-send/🟦️.ts";
import type { MutationEnvelope, WireAckStage } from "@semio-tech/framework-replication";
import { encodeBackboneMessage, hubTransientApplyRefusalV1, hubCommandRejectionV1 } from "../../../../🟦️";
import type { CommandAckOutcome } from "../../../../🟦️";
import { type ArtifactState, emitEvent } from "../🧾️document-state/🟦️.ts";
import { flushMutationsToHubIfReady, refusedBatchWithdrawal, releaseDocumentBackboneOwnership, returnToOutboxFront } from "../📮️hub-outbox/🟦️.ts";
import { requireArtifactRebootstrap } from "../🚀️artifact-bootstrap/🟦️.ts";
import { requestDocumentActorRecoveryV1 } from "../📥️execution-target-read/🟦️.ts";
import { emitMutationEvent, fromWireEnvelope } from "../🌉️wire-bridge/🟦️.ts";
import { hubBinding } from "../🧩️actor-wire-helpers/🟦️.ts";
import { resendAfterTransientRefusal } from "../🛰️hub-relay/🟦️.ts";
import { documentAwaitsBrowserActor, setStatus } from "../🚦️document-status/🟦️.ts";
import { selectCommittedAtomicHubRows } from "../📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { forgetHeldImages, noteImagesAccepted, refusedForMissingBlobs } from "../🫧️blob-transfer/🚚️document/🟦️.ts";

/** 🔁️ Applies the hub's correction of one of this human's refused or transformed batches: the batch is withdrawn by its ids
 * from whichever instance holds the live document — the verified browser actor or the Shell's local one — and that instance
 * replays what remains. A transformed batch is then followed by the hub's replacement; a browser actor takes it by
 * rebootstrapping from the hub's authoritative pair, on which the batches queued behind it replay. */
async function applyAckCorrection(state: ArtifactState, withdrawn: readonly string[], replacement: MutationEnvelope | null): Promise<void> {
  if (withdrawn.length === 0) return;
  const retraction = encodeBackboneMessage({ kind: "retract", mutationIds: [...withdrawn] }),
    reservation = state.browserActorReservation;
  if (reservation !== null) {
    if (replacement !== null) {
      await requireArtifactRebootstrap(state);
      return;
    }
    try {
      await reservation.receiveBackbone(retraction);
    } catch (error) {
      console.error("[backbone-worker] the browser actor child refused a retraction; reopening from the last confirmed state", state.config.documentId, error);
      requestDocumentActorRecoveryV1(state, "inbound-frame");
    }
    return;
  }
  if (hubBinding(state.config)) emitEvent(state, { kind: "documentBackbone", message: retraction });
  if (replacement !== null) emitMutationEvent(state, [replacement]);
}

/** 🕸️ The queued envelopes that depend, directly or through one another, on one of `refused`: an undo, commit or
 * supersession of a withdrawn operation. The hub would refuse each for good, together with whatever shares its batch. */
function queuedDependents(state: ArtifactState, refused: readonly string[]): MutationEnvelope[] {
  const gone = new Set(refused);
  const dependents = new Set<MutationEnvelope>();
  for (let grew = true; grew; ) {
    grew = false;
    for (const envelope of state.outbox) {
      const exact = state.exactLocalEnvelopes.get(envelope)?.envelope;
      if (dependents.has(envelope) || !(exact?.dependencies ?? envelope.deps ?? []).some((dependency) => gone.has(dependency))) continue;
      dependents.add(envelope);
      gone.add(exact?.mutation_id ?? envelope.id);
      grew = true;
    }
  }
  return state.outbox.filter((envelope) => dependents.has(envelope));
}

/** 📮️ Resolves one outbound `Commands` batch's terminal `Applied` stage — mirrors the Rust actor's
 * `handle_ack`. `pendingMutations` (the UI-facing "unconfirmed" count) is trimmed by id, the same
 * way the old per-operation `ack` frame used to. */
export function handleAck(state: ArtifactState, batchId: number, stages: readonly WireAckStage[]): Promise<void> {
  const socket = state.socket;
  return trackLegacySendV1(state, state.openClientInstanceId, () => handleAckOwnedV1(state, batchId, stages), TRACKED_LEGACY_SEND_MAXIMUM_V1,
    () => state.socket === socket && !state.artifactRebootstrapRequired && !state.artifactBootstrap
      && stages.every(stage => typeof stage !== "object" || !("Applied" in stage) || stage.Applied.outcome === "Accepted"));
}

async function handleAckOwnedV1(state: ArtifactState, batchId: number, stages: readonly WireAckStage[]): Promise<void> {
  for (const stage of stages) {
    if (typeof stage !== "object" || !("Applied" in stage)) continue;
    const sent = state.pendingBatches.get(batchId);
    if (!sent) continue;
    const outcome = stage.Applied.outcome;
    if (typeof outcome === "object" && "Rejected" in outcome && hubTransientApplyRefusalV1(outcome.Rejected.messages)) {
      state.pendingBatches.delete(batchId);
      resendAfterTransientRefusal(state, sent);
      continue;
    }
    if (typeof outcome === "object" && "Rejected" in outcome && refusedForMissingBlobs(outcome.Rejected.messages)) {
      state.pendingBatches.delete(batchId);
      forgetHeldImages(state, sent);
      returnToOutboxFront(state, sent);
      continue;
    }
    const withdrawn = outcome === "Accepted" ? [] : [...refusedBatchWithdrawal(state, sent)];
    const dependents = queuedDependents(state, withdrawn);
    withdrawn.push(...refusedBatchWithdrawal(state, dependents));
    const settled = [...sent, ...dependents];
    releaseDocumentBackboneOwnership(state, settled);
    state.pendingBatches.delete(batchId);
    noteImagesAccepted(state);
    state.outbox = state.outbox.filter((envelope) => !dependents.includes(envelope));
    const settledIds = new Set(settled.map((envelope) => envelope.id));
    state.pendingMutations = state.pendingMutations.filter((envelope) => !settledIds.has(envelope.id));

    let ackOutcome: CommandAckOutcome;
    let reorder = false;
    if (outcome === "Accepted") {
      if (state.transientRefusal?.timer != null) clearTimeout(state.transientRefusal.timer);
      state.transientRefusal = null;
      ackOutcome = { kind: "accepted" };
      reorder = state.remoteFoldedOverLocal && state.pendingMutations.length === 0 && documentAwaitsBrowserActor(state);
    } else if ("Transformed" in outcome) {
      await applyAckCorrection(state, withdrawn, fromWireEnvelope(outcome.Transformed.envelope));
      ackOutcome = { kind: "transformed" };
    } else {
      await applyAckCorrection(state, withdrawn, null);
      ackOutcome = hubCommandRejectionV1(outcome.Rejected);
    }
    setStatus(state, { pendingMutations: state.pendingMutations.length });
    emitEvent(state, { kind: "commandOutcome", batchId, outcome: ackOutcome });
    if (reorder) await requireArtifactRebootstrap(state);
  }
  flushMutationsToHubIfReady(state);
}

/** ✅️ Settles this replica's own operations the hub's log already holds: a `Commands` frame (a catch-up tail or a relay) that carries
 * an operation still in the outbox or a pending batch proves the hub committed it although its `Ack` was lost with the socket, so it
 * leaves both (an emptied batch leaves too), its retention is released, its echo stays suppressed, and it is never resent — a
 * resend is re-stamped and the hub refuses it as a replayed operation. TS twin of the Rust `settle_committed_envelopes`, both
 * replaying the parity scenario `lost-ack-committed-op-settles` (`🔄️sync/⚖️parity/🧫️fixtures`). */
export function settleCommittedEnvelopes(state: ArtifactState, committedIds: readonly string[]): void {
  const committed = new Set(committedIds);
  const settled = new Set<MutationEnvelope>();
  const keep = (envelope: MutationEnvelope): boolean => {
    if (!committed.has(state.exactLocalEnvelopes.get(envelope)?.envelope.mutation_id ?? envelope.id)) return true;
    settled.add(envelope);
    return false;
  };
  const outbox = state.outbox.filter(keep);
  const batches = [...state.pendingBatches].map(([batchId, batch]) => [batchId, batch.filter(keep)] as const);
  const atomic = selectCommittedAtomicHubRows(state, committed);
  for (const row of atomic.rows) settled.add(row);
  if (settled.size === 0) return;
  releaseDocumentBackboneOwnership(state, [...settled]);
  state.outbox = outbox;
  for (const [batchId, kept] of batches) {
    if (kept.length === 0) state.pendingBatches.delete(batchId);
    else state.pendingBatches.set(batchId, kept);
  }
  atomic.take();
  state.pendingMutations = state.pendingMutations.filter((envelope) => !settled.has(envelope));
  setStatus(state, { pendingMutations: state.pendingMutations.length });
  flushMutationsToHubIfReady(state);
}
