/** 🛰️ Owns the authenticated Hub path for complete original document edits. */
import { AtomicDocumentAssembly, atomicBackbonePart, type AtomicDocumentRows } from "../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧩️atomic-group/🟦️.ts";
import { decodeAtomicDocumentBackboneBatch } from "../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { encodeBackboneMessage, type DocumentBackboneTransportMessage } from "../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS, decodeServerFrame, type WireAckStage, type WireFrontierSummary } from "@semio-tech/framework-replication";
import { hubCommandRejectionV1, hubTransientApplyRefusalV1 } from "../../../../🟦️";
import { closeHubSocketV1 } from "@semio-tech/framework/directory/client/socket-close";
import { artifacts, emitEvent, type ArtifactState } from "../🧾️document-state/🟦️.ts";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { admitAtomicEdit, atomicEditBackbone, flushMutationsToHubIfReady, releaseDocumentBackboneOwnership } from "../📮️hub-outbox/🟦️.ts";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../⚙️constants/🟦️.ts";
import { requestDocumentActorRecoveryV1 } from "../📥️execution-target-read/🟦️.ts";
import { decodeServerAtomicDocumentPart } from "./📡️wire.ts";
import { documentAwaitsBrowserActor, retainBackboneBeforeBrowserActor, setStatus } from "../🚦️document-status/🟦️.ts";
import { type AtomicEdit, outgoing, selectCommittedAtomicHubRows, type Outgoing, type Row } from "./🚿️queue/🟦️.ts";
import { forgetHeldImages, refusedForMissingBlobs } from "../🫧️blob-transfer/🚚️document/🟦️.ts";
import { finishCatchupIfReady } from "../🏁️catch-up/🟦️.ts";

type HostPart = Extract<DocumentBackboneTransportMessage, { kind: "atomic-part" }>;
type Incoming = { assembly: AtomicDocumentAssembly<Row>; frontier: WireFrontierSummary | null; nextOrdinal: number };
const incoming = new WeakMap<WebSocket, Incoming>();

function assertCurrent(state: ArtifactState, socket?: WebSocket): void {
  if (state.closed || artifacts.get(state.runtimeKey) !== state || (socket !== undefined && state.socket !== socket)) {
    throw new Error("atomic Hub group: retired document binding");
  }
}

function outgoingSlot(state: ArtifactState): Outgoing {
  let slot = outgoing.get(state);
  if (!slot) {
    slot = { assembly: null, queue: [], heldBytes: 0, heldMessages: 0, flight: null, retry: null, refused: false };
    outgoing.set(state, slot);
  }
  return slot;
}

function retireHeldParts(state: ArtifactState, slot: Outgoing): void {
  state.pendingDocumentBackboneBytes -= slot.heldBytes;
  state.pendingDocumentBackboneMessages -= slot.heldMessages;
  slot.heldBytes = 0;
  slot.heldMessages = 0;
}

/** 📦️ Holds one part of a locally authored group; the last part seals the group, stores it durably and answers its rows. */
export async function relayAtomicHubPart(state: ArtifactState, item: HostPart): Promise<readonly MutationEnvelope[]> {
  assertCurrent(state);
  const actor = state.actor;
  if (!state.hubActorReady || !actor || state.executionTargetLease?.fields().grant.write !== true) throw new Error("atomic Hub group: write authority");
  const scope = { documentId: state.config.documentId, actor, generation: state.openClientInstanceId };
  const slot = outgoingSlot(state);
  slot.assembly ??= new AtomicDocumentAssembly(scope, decodeAtomicDocumentBackboneBatch);
  if (state.pendingDocumentBackboneMessages + 1 > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages ||
      state.pendingDocumentBackboneBytes + item.message.length > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes) {
    throw new Error("atomic Hub group: outbox capacity");
  }
  if (slot.sealing) throw new Error("atomic backbone: stale binding");
  const completion = slot.assembly.retain(scope, item.part);
  slot.heldBytes += item.message.length;
  slot.heldMessages += 1;
  state.pendingDocumentBackboneBytes += item.message.length;
  state.pendingDocumentBackboneMessages += 1;
  if (!completion) return [];
  slot.sealing = true;
  let edit: AtomicEdit;
  try {
    const sealed = await completion;
    assertCurrent(state);
    if (outgoing.get(state) !== slot) throw new Error("atomic Hub group: retired document binding");
    if (state.pendingMutations.length + sealed.envelopes.length > PENDING_MUTATIONS_QUEUE_LIMIT) throw new Error("atomic Hub group: mutation queue capacity");
    edit = admitAtomicEdit(state, sealed.editId, sealed.envelopes, sealed.parts, slot.heldBytes, slot.heldMessages);
    slot.heldBytes = 0;
    slot.heldMessages = 0;
  } catch (error) {
    if (outgoing.get(state) === slot) retireHeldParts(state, slot);
    throw error;
  } finally {
    delete slot.sealing;
  }
  slot.queue.push(edit);
  setStatus(state, { pendingMutations: state.pendingMutations.length });
  flushMutationsToHubIfReady(state);
  return edit.rows;
}

/** 🔁️ Takes back a group an earlier page stored; `false` when it is already held. */
export function restoreAtomicHubEdit(state: ArtifactState, edit: AtomicEdit): boolean {
  const slot = outgoingSlot(state);
  if (slot.queue.some(held => held.editId === edit.editId)) return false;
  slot.queue.push(edit);
  return true;
}

export function atomicHubBackbone(state: ArtifactState): Uint8Array[] {
  return outgoing.get(state)?.queue.flatMap(atomicEditBackbone) ?? [];
}

/** 🚮️ A person gave the unsaved groups up. */
export function discardAtomicHubEdits(state: ArtifactState): void {
  const slot = outgoing.get(state);
  if (!slot) return;
  if (slot.retry !== null) clearTimeout(slot.retry);
  slot.retry = null;
  slot.flight = null;
  slot.queue.length = 0;
  slot.assembly?.retire();
  outgoing.delete(state);
  retireHeldParts(state, slot);
}

export function retireAtomicHubSocket(state: ArtifactState, socket: WebSocket, reason = ""): void {
  incoming.get(socket)?.assembly.retire();
  incoming.delete(socket);
  const slot = outgoing.get(state);
  if (slot?.flight?.socket !== socket) return;
  slot.flight = null;
  if (!reason.startsWith("invalid-atomic-document")) return;
  slot.refused = true;
  setStatus(state, { writeFailure: { code: "hub-rejected" } });
}

export function retireAtomicHubDocument(state: ArtifactState): void {
  if (state.socket) retireAtomicHubSocket(state, state.socket);
  const slot = outgoing.get(state);
  if (!slot) return;
  slot.assembly?.retire();
  if (slot.retry !== null) clearTimeout(slot.retry);
  outgoing.delete(state);
  retireHeldParts(state, slot);
}

/** 🧾️ Requires the durable same-frame receipt before reporting an accepted atomic group. */
export function atomicHubAckDispositionV1(stages:readonly WireAckStage[]):"pending"|"accepted"|"rejected"{
 const applied=stages.filter(stage=>typeof stage!=="string"&&"Applied" in stage);if(applied.length!==1)return "pending";const stage=applied[0];if(!stage||typeof stage==="string"||!("Applied" in stage))return "pending";return stage.Applied.outcome==="Accepted"?(stages.includes("Persisted")?"accepted":"pending"):"rejected";
}

export function acknowledgeAtomicHubGroup(state: ArtifactState, id: number, stages: readonly WireAckStage[]): boolean {
  const slot = outgoing.get(state);
  if (!slot || slot.flight?.id !== id || slot.flight.socket !== state.socket) return false;
  if (atomicHubAckDispositionV1(stages) === "pending") return true;
  const applied = stages.find(stage => typeof stage !== "string" && "Applied" in stage);
  if (applied === undefined || typeof applied === "string" || !("Applied" in applied)) return true;
  const report = applied.Applied.outcome;
  const rejected = typeof report === "object" && "Rejected" in report ? report.Rejected : null;
  const lacksBlobs = rejected !== null && refusedForMissingBlobs(rejected.messages);
  if (lacksBlobs) forgetHeldImages(state, slot.queue[0]!.rows);
  if (rejected && (lacksBlobs || hubTransientApplyRefusalV1(rejected.messages))) {
    slot.flight = null;
    slot.retry = setTimeout(() => { slot.retry = null; flushMutationsToHubIfReady(state); }, 500);
    return true;
  }
  const settled = new Set(slot.queue[0]!.rows);
  releaseDocumentBackboneOwnership(state, [...settled]);
  slot.flight = null;
  slot.queue.shift();
  state.pendingMutations = state.pendingMutations.filter(row => !settled.has(row));
  setStatus(state, { pendingMutations: state.pendingMutations.length });
  if (report !== "Accepted") {
    if (rejected) emitEvent(state, { kind: "commandOutcome", batchId: id, outcome: hubCommandRejectionV1(rejected) });
    requestDocumentActorRecoveryV1(state, "inbound-frame");
  } else {
    emitEvent(state, { kind: "commandOutcome", batchId: id, outcome: { kind: "accepted" } });
  }
  return true;
}

export async function deliverAtomicHubPacket(state: ArtifactState, socket: WebSocket, bytes: Uint8Array): Promise<boolean> {
  const packet = decodeServerAtomicDocumentPart(bytes);
  if (!packet) return false;
  assertCurrent(state, socket);
  if (state.artifactBootstrap || state.artifactRebootstrapRequired) throw new Error("atomic Hub group: bootstrap frontier");
  const scope = { documentId: state.config.documentId, actor: state.pendingSocketActorId ?? state.actor, generation: state.openClientInstanceId };
  let slot = incoming.get(socket);
  try {
    if (!slot) {
      slot = { assembly: new AtomicDocumentAssembly(scope, decodeAtomicDocumentBackboneBatch, true), frontier: null, nextOrdinal: 0 };
      incoming.set(socket, slot);
    }
    if (atomicBackbonePart(packet.part)?.ordinal !== slot.nextOrdinal++) throw new Error("atomic Hub group: physical order");
    if (packet.frontier.length !== 0) {
      const { lane, frame } = decodeServerFrame(packet.frontier);
      if (lane !== "command" || typeof frame !== "object" || !("Ack" in frame) || frame.Ack.batch_id !== 0 || frame.Ack.stages.length !== 0 || frame.Ack.frontier.document_id !== scope.documentId) {
        throw new Error("atomic Hub group: frontier binding");
      }
      slot.frontier = frame.Ack.frontier;
    }
    const sealed = await slot.assembly.admit(scope, packet.part);
    assertCurrent(state, socket);
    if (sealed === undefined) return true;
    const frontier = slot.frontier;
    if (frontier?.head_edit_id !== sealed.editId) throw new Error("atomic Hub group: edit frontier");
    incoming.delete(socket);
    const committed = selectCommittedAtomicHubRows(state, new Set(sealed.envelopes.map(row => row.mutation_id)));
    if (committed.rows.length > 0) {
      releaseDocumentBackboneOwnership(state, committed.rows);
      committed.take();
      state.pendingMutations = state.pendingMutations.filter(row => !committed.rows.includes(row));
      setStatus(state, { pendingMutations: state.pendingMutations.length });
    }
    const reservation = state.browserActorReservation;
    for (const envelopes of sealed.parts) {
      assertCurrent(state, socket);
      const message = encodeBackboneMessage({ kind: "mutations", envelopes });
      if (reservation) await reservation.receiveBackbone(message);
      else if (documentAwaitsBrowserActor(state)) retainBackboneBeforeBrowserActor(state, message);
      else emitEvent(state, { kind: "documentBackbone", message });
    }
    assertCurrent(state, socket);
    if (state.frontier === null || frontier.last_commit_seq >= state.frontier.last_commit_seq) state.frontier = frontier;
    finishCatchupIfReady(state);
    return true;
  } catch (error) {
    retireAtomicHubSocket(state, socket);
    closeHubSocketV1(socket, "actorMismatch");
    throw error;
  }
}
