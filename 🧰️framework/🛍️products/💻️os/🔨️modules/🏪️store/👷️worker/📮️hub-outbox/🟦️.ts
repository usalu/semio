import { DOCUMENT_BACKBONE_BATCH_LIMITS, DOCUMENT_BACKBONE_RETENTION_LIMITS, isShareableOperation } from "@semio-tech/framework-replication";
import type { MutationEnvelope, ExactWireMutationEnvelope, WireFrontierSummary } from "@semio-tech/framework-replication";
import type { CommandAckOutcome } from "../../../../🟦️";
import { localCommandRejectionV1 } from "../../../../🟦️";
import { type ArtifactState, emitEvent } from "../🧾️document-state/🟦️.ts";
import { encodeBackboneMessage } from "../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { noteAuthoredEnvelopeIds } from "../../../../🟦️";
import { exactWireEnvelope, opaqueEnvelopeFromWire, nextWireTimestamp, toWireEnvelope } from "../🌉️wire-bridge/🟦️.ts";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../⚙️constants/🟦️.ts";
import type { DurableWriter } from "./🗄️durable/🟦️.ts";
import { nextHubBatch, type HubBatchRow } from "./✂️batch-cut/🟦️.ts";
import { atomicHubBarrier, atomicHubRows, flushPendingAtomicHubGroup, madeOrder, type AtomicEdit } from "../📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { hubImagesHeld } from "../🫧️blob-transfer/🚚️document/🟦️.ts";
import { submitHubBatch } from "../🫥️payload-transfer/🚚️document/🟦️.ts";
import { archiveBinding, setStatus } from "../🚦️document-status/🟦️.ts";
import { hubBinding } from "../🧩️actor-wire-helpers/🟦️.ts";

const durableWriters = new WeakMap<ArtifactState, DurableWriter>();
/** 🔂️ Envelopes restored from disk: the hub may already hold any of them. */
const restoredEnvelopes = new WeakSet<MutationEnvelope>();

const operationId = (state: ArtifactState, envelope: MutationEnvelope): string => state.exactLocalEnvelopes.get(envelope)?.envelope.mutation_id ?? envelope.id;

export function bindDurableOutbox(state: ArtifactState, writer: DurableWriter): void {
  durableWriters.set(state, writer);
}

export function durableOutboxBound(state: ArtifactState): DurableWriter | undefined {
  return durableWriters.get(state);
}

/** 📬️ The backbone messages that replay one atomic edit as the group it was authored as. */
export function atomicEditBackbone(edit: AtomicEdit): Uint8Array[] {
  return edit.parts.map((part) => encodeBackboneMessage({ kind: "mutations", envelopes: part }));
}

/** 🔒️ Admits one sealed atomic edit: its rows become pending and reach the durable outbox in one append, hence one
 * transaction, so a stopped page leaves either every row or none. The first row carries the retention charge and the parts. */
export function admitAtomicEdit(state: ArtifactState, editId: string, sealed: readonly ExactWireMutationEnvelope[], parts: readonly Uint8Array[], bytes: number, messages: number): AtomicEdit {
  const rows = sealed.map(opaqueEnvelopeFromWire);
  rows.forEach((row, index) => state.exactLocalEnvelopes.set(row, { envelope: sealed[index]!, bytes: index === 0 ? bytes : 0, messages: index === 0 ? messages : 0 }));
  noteAuthoredEnvelopeIds(state.ingestedMutationIds, sealed.map((row) => row.mutation_id));
  state.pendingMutations.push(...rows);
  durableWriters.get(state)?.append(
    sealed.map((exact, index) => ({ id: exact.mutation_id, dependencies: exact.dependencies, payload: { exact, group: { id: editId, size: sealed.length, ...(index === 0 ? { parts } : {}) } } })),
  );
  return { editId, rows, parts };
}

/** 🔁️ Puts restored envelopes in front of the outbox; `replayed` marks them as already applied to the local document, so their
 * echo is not applied again. Answers those that were not held yet. */
export function restoreToOutbox(state: ArtifactState, envelopes: readonly MutationEnvelope[], replayed: boolean): MutationEnvelope[] {
  const held = new Set([...state.outbox, ...[...state.pendingBatches.values()].flat()].map((envelope) => operationId(state, envelope)));
  const restored = envelopes.filter((envelope) => !held.has(operationId(state, envelope)));
  for (const envelope of restored) {
    restoredEnvelopes.add(envelope);
    if (replayed) state.ingestedMutationIds.add(operationId(state, envelope));
  }
  state.pendingMutations.push(...restored);
  returnToOutboxFront(state, restored);
  return restored;
}

export function documentBackboneAdmissionReady(state: ArtifactState): boolean {
  if (state.artifactBootstrap !== null || state.artifactRebootstrapRequired || state.requiredTailFrontier !== null) return false;
  if (state.currentPack === null || state.currentSpr === null || state.frontier === null || state.verifiedColdPair === null) return false;
  try {
    state.verifiedColdPair.assertCurrent();
    return true;
  } catch {
    return false;
  }
}

function documentBackboneRelayReady(state: ArtifactState): boolean {
  return state.hubActorReady && state.socket?.readyState === WebSocket.OPEN && documentBackboneAdmissionReady(state);
}

/** 📦️ Bounds of one `Commands` batch. The outbox drains ack-clocked — one batch in flight per document, the next after its `Ack` —
 * in batches of at most this many envelopes and {@link HUB_OUTBOX_BATCH_BYTES} wire bytes, one edit larger than that alone and whole, so a queue that grew during a
 * connection shortage never reaches the hub as one oversized batch (ticket 26/09/23 C12, run `c12short3`: a whole-outbox batch
 * was refused `DB I/O aggregate admission exhausted` and every keystroke typed during the cut was lost), and nothing is ever sent
 * behind a batch whose outcome is unknown: a transiently refused batch goes out again FIRST, and a later batch whose envelopes
 * depend on it can never reach the hub before it (the hub refuses those for good: `dependency names an unknown edit`). */
const HUB_OUTBOX_BATCH_ENVELOPES = 16;
/** 📦️ Wire bytes a batch of several edits is filled up to: half the store's cut, as the hub admits it beside others. */
const HUB_OUTBOX_BATCH_BYTES = 131_072;

/** 📨️ The outbox as batch rows, each stamped for the wire only when the cut reaches it. */
function* outboxRows(state: ArtifactState, waiting: ReadonlySet<string>): Generator<HubBatchRow & { envelope: MutationEnvelope; wire: ExactWireMutationEnvelope }> {
  const madeAt = madeOrder(state), barrier = atomicHubBarrier(state, madeAt);
  for (const envelope of state.outbox) {
    const held = madeAt(envelope) > barrier || (state.exactLocalEnvelopes.get(envelope)?.envelope.dependencies ?? envelope.deps ?? []).some((dependency) => waiting.has(dependency));
    const wire = hubWireEnvelope(state, envelope);
    const bytes = wire.mutation_id.length + wire.document_id.length + wire.actor.length + wire.diff.schema.length + wire.diff.payload.length + wire.inverse.schema.length + wire.inverse.payload.length + wire.dependencies.reduce((sum, dependency) => sum + dependency.length, 0) + wire.target.reduce((sum, segment) => sum + segment.length, 0);
    yield { envelope, wire, edit: wire.transaction?.id ?? null, bytes, alone: restoredEnvelopes.has(envelope), held };
  }
}

/** 🚿️ Sends the outbox's next bounded batch once the socket is live, no batch awaits its `Ack` and no transient refusal is backing
 * off. Called on every relay, `Ack`, authenticated `Session`, catch-up completion, link restore and refusal timer. An edit
 * restored from disk travels alone: the hub may hold it already, and it answers a whole batch from the receipt of the batch's last
 * operation when it holds that one. */
export function flushMutationsToHubIfReady(state: ArtifactState): void {
  if (!documentBackboneRelayReady(state) || state.pendingBatches.size > 0 || state.transientRefusal?.timer != null) return;
  if (!hubImagesHeld(state, [...atomicHubRows(state), ...state.outbox], () => flushMutationsToHubIfReady(state))) return;
  if (flushPendingAtomicHubGroup(state) || state.outbox.length === 0) return;
  const limit = state.transientRefusal?.batchLimit ?? HUB_OUTBOX_BATCH_ENVELOPES;
  const waiting = new Set(atomicHubRows(state).map((row) => operationId(state, row)));
  const batch = nextHubBatch(outboxRows(state, waiting), { envelopes: limit, bytes: HUB_OUTBOX_BATCH_BYTES });
  if (batch.length === 0) return;
  const envelopes = batch.map((row) => row.envelope);
  const wireEnvelopes = batch.map((row) => row.wire);
  state.outbox.splice(0, envelopes.length);
  const batchId = state.nextBatchId;
  state.nextBatchId += 1;
  state.pendingBatches.set(batchId, envelopes);
  submitHubBatch(state, batchId, wireEnvelopes, batch.reduce((sum, row) => sum + row.bytes, 0));
}

/** 🌉️ One outbound envelope as this socket's actor sends it: the exact causal envelope a bound port authored — its authored
 * `(hlc, id)` kept, only the actor rewritten to the socket's subject, the TS twin of the Rust actors' relay — or the TS twin's
 * {@link toWireEnvelope} stamped on this worker's clock. */
function hubWireEnvelope(state: ArtifactState, envelope: MutationEnvelope): ExactWireMutationEnvelope {
  const exact = state.exactLocalEnvelopes.get(envelope)?.envelope;
  if (exact === undefined) return exactWireEnvelope(toWireEnvelope(envelope, nextWireTimestamp(state), state.actor));
  return { ...exact, actor: state.actor };
}

/** ⏮️ Puts envelopes that were sent but never applied back at the FRONT of the outbox, in their send order: they precede everything
 * queued behind them. */
export function returnToOutboxFront(state: ArtifactState, envelopes: readonly MutationEnvelope[]): void {
  if (envelopes.length === 0) return;
  const ids = new Set(envelopes.map((envelope) => envelope.id));
  state.outbox = [...envelopes, ...state.outbox.filter((envelope) => !ids.has(envelope.id))];
}

/** 🚨️ Local pending-mutation queue overflow (finding 5) — a mutation is NEVER silently dropped: a
 * batch that would push {@link ArtifactState.pendingMutations} past
 * {@link PENDING_MUTATIONS_QUEUE_LIMIT} is rejected wholesale and reported through the exact same
 * {@link CommandAckOutcome} vocabulary a real hub rejection uses (`kind: "rejected"`), so the
 * caller needs no separate "local overflow" code path to show the pressure — it is a
 * `commandOutcome` event either way. `batchId` counts down from -1, a range the hub-assigned ids
 * in {@link relayMutationsToHub} (which start at 0 and only increase) can never reach, so the two
 * id spaces never collide. */
let nextLocalOverflowBatchId = -1;

/** 🚫️ Emits one local refusal — answered before any queue, socket frame or retry exists — in the one
 * {@link CommandAckOutcome} rejection contract a hub refusal also arrives in. */
export function rejectLocally(state: ArtifactState, outcome: CommandAckOutcome): void {
  const batchId = nextLocalOverflowBatchId;
  nextLocalOverflowBatchId -= 1;
  if (outcome.kind === "rejected") console.error("[backbone-worker] refused a local batch", state.config.documentId, outcome.code, outcome.detail ?? {});
  emitEvent(state, { kind: "commandOutcome", batchId, outcome });
}

/** 🚫️ Terminal local rejection for a verified viewer-only execution target. */
export function rejectReadOnlyExecutionTarget(state: ArtifactState, envelopes: readonly MutationEnvelope[]): void {
  rejectLocally(state, localCommandRejectionV1("local.read-only", "execution target is read-only", { envelopes: envelopes.length }));
}

export function rejectMutationQueueOverflow(state: ArtifactState, envelopes: readonly MutationEnvelope[]): void {
  rejectLocally(state, localCommandRejectionV1("local.queue-full", "pending mutation queue full", { envelopes: envelopes.length, limit: PENDING_MUTATIONS_QUEUE_LIMIT }));
}

export function rejectDocumentBackboneCapacity(state: ArtifactState, envelopes: readonly MutationEnvelope[], bytes: number): void {
  rejectLocally(state, localCommandRejectionV1("local.backbone-capacity", "document backbone pending capacity", { envelopes: envelopes.length, bytes, limit: DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes }));
}

export function rejectDocumentBackboneBootstrapAdmission(state: ArtifactState, bytes: number): void {
  rejectLocally(state, localCommandRejectionV1("local.backbone-pair-unavailable", "document backbone canonical pair unavailable", { bytes }));
}

export function releaseDocumentBackboneOwnership(state: ArtifactState, envelopes: readonly MutationEnvelope[]): void {
  durableWriters.get(state)?.remove(envelopes.map((envelope) => operationId(state, envelope)).filter((id) => !state.localOnly.has(id)));
  let releasedBytes = 0;
  let releasedMessages = 0;
  for (const envelope of envelopes) {
    const retained = state.exactLocalEnvelopes.get(envelope);
    if (retained === undefined) continue;
    releasedBytes += retained.bytes;
    releasedMessages += retained.messages;
    state.exactLocalEnvelopes.delete(envelope);
  }
  if (releasedBytes > state.pendingDocumentBackboneBytes || releasedMessages > state.pendingDocumentBackboneMessages) throw new Error("document backbone: retained byte ledger underflow");
  state.pendingDocumentBackboneBytes -= releasedBytes;
  state.pendingDocumentBackboneMessages -= releasedMessages;
}

/** 🔙️ The ids a batch the hub did not take as sent is withdrawn by: the store takes exactly these operations and history
 * transitions out of its history and replays what remains. No inverse is replayed. The TS twin of the Rust actor's
 * `withdraw_refused`. */
export function refusedBatchWithdrawal(state: ArtifactState, sent: readonly MutationEnvelope[]): readonly string[] {
  return sent.map((envelope) => state.exactLocalEnvelopes.get(envelope)?.envelope.mutation_id ?? envelope.id);
}

export function equalByteArrays(left: ArrayLike<number>, right: ArrayLike<number>): boolean {
  if (left.length !== right.length) return false;
  for (let index = 0; index < left.length; index++) if (left[index] !== right[index]) return false;
  return true;
}

export function equalFrontiers(left: WireFrontierSummary, right: WireFrontierSummary): boolean {
  return left.document_id === right.document_id && left.head_edit_ordinal === right.head_edit_ordinal && left.head_edit_id === right.head_edit_id && left.last_commit_seq === right.last_commit_seq && equalByteArrays(left.chain_hash, right.chain_hash);
}

/** 🏠️ Takes out of one authored batch what other people cannot receive — all of it once any operation is too large to be
 * shared or depends on a kept one, since a batch is one edit — and keeps it on this device: in the durable outbox, never sent, counted as `localOnly` in the status.
 * Answers what the hub gets. The TS twin of the Rust actors' `withhold_unshareable`. */
export function withholdUnshareable(state: ArtifactState, envelopes: readonly MutationEnvelope[]): readonly MutationEnvelope[] {
  if (hubBinding(state.config) === null) return envelopes;
  const shared: MutationEnvelope[] = [];
  const held: MutationEnvelope[] = [];
  const stored: ExactWireMutationEnvelope[] = [];
  const whole = envelopes.some((envelope) => {
    const exact = state.exactLocalEnvelopes.get(envelope)?.envelope;
    return exact !== undefined && (!isShareableOperation(exact) || exact.dependencies.some((dependency) => state.localOnly.has(dependency)));
  });
  for (const envelope of envelopes) {
    const retained = state.exactLocalEnvelopes.get(envelope);
    if (retained === undefined || !whole) {
      shared.push(envelope);
      continue;
    }
    state.localOnly.set(retained.envelope.mutation_id, retained.envelope);
    state.pendingDocumentBackboneBytes -= retained.bytes;
    state.pendingDocumentBackboneMessages -= retained.messages;
    state.exactLocalEnvelopes.set(envelope, { envelope: retained.envelope, bytes: 0, messages: 0 });
    held.push(envelope);
    stored.push(retained.envelope);
  }
  if (held.length === 0) return envelopes;
  const writer = durableWriters.get(state);
  writer?.append(stored.map((exact) => ({ id: exact.mutation_id, dependencies: exact.dependencies, payload: { exact, localOnly: true } })));
  if (writer !== undefined && archiveBinding(state.config) === null) {
    const stays = new Set(held);
    state.pendingMutations = state.pendingMutations.filter((envelope) => !stays.has(envelope));
  }
  setStatus(state, { localOnly: state.localOnly.size, pendingMutations: state.pendingMutations.length });
  return shared;
}

export function queueOutbox(state: ArtifactState, envelopes: readonly MutationEnvelope[]): void {
  const queued = new Set(state.outbox.map((envelope) => envelope.id));
  for (const envelope of envelopes) {
    if (!queued.has(envelope.id)) {
      queued.add(envelope.id);
      state.outbox.push(envelope);
    }
  }
  durableWriters.get(state)?.append(
    envelopes.map((envelope) => {
      const exact = state.exactLocalEnvelopes.get(envelope)?.envelope;
      return { id: operationId(state, envelope), dependencies: exact?.dependencies ?? envelope.deps ?? [], payload: exact === undefined ? { domain: envelope } : { exact } };
    }),
  );
}

export function requeuePendingBatches(state: ArtifactState): void {
  const batches = [...state.pendingBatches.entries()].sort(([left], [right]) => left - right);
  state.pendingBatches.clear();
  returnToOutboxFront(state, batches.flatMap(([, envelopes]) => envelopes));
}
