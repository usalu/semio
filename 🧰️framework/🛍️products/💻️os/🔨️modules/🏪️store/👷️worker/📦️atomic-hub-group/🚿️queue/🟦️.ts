/** 🚿️ The atomic groups of each document that the hub has not settled, and the send of the oldest one. A leaf below both the group admission and the ordinary outbox. */
import type { AtomicDocumentAssembly } from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧩️atomic-group/🟦️.ts";
import type { decodeAtomicDocumentBackboneBatch } from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { setStatus } from "../../🚦️document-status/🟦️.ts";
import { encodeClientAtomicDocumentPart } from "../📡️wire.ts";

/** 🧷️ One sealed atomic edit: its causal rows and the physical parts that carry it verbatim. */
export type AtomicEdit = Readonly<{ editId: string; rows: readonly MutationEnvelope[]; parts: readonly Uint8Array[] }>;

export type Row = ReturnType<typeof decodeAtomicDocumentBackboneBatch>[number];
type SocketFlight = Readonly<{ id: number; socket: WebSocket }>;
export type Outgoing = {
  assembly: AtomicDocumentAssembly<Row> | null;
  readonly queue: AtomicEdit[];
  heldBytes: number;
  heldMessages: number;
  sealing?: true;
  flight: SocketFlight | null;
  retry: ReturnType<typeof setTimeout> | null;
  refused: boolean;
};
export const outgoing = new WeakMap<ArtifactState, Outgoing>();

/** 🧾️ The rows of every group the hub has not settled. */
export function atomicHubRows(state: ArtifactState): MutationEnvelope[] {
  return outgoing.get(state)?.queue.flatMap(edit => [...edit.rows]) ?? [];
}

/** 🧾️ Selects groups the hub's log holds whole; the caller retires the selection after releasing its rows. */
export function selectCommittedAtomicHubRows(state: ArtifactState, committedIds: ReadonlySet<string>): { rows: MutationEnvelope[]; take: () => void } {
  const slot = outgoing.get(state);
  const groups = slot?.queue.filter(edit => edit.rows.every(row => committedIds.has(state.exactLocalEnvelopes.get(row)?.envelope.mutation_id ?? row.id))) ?? [];
  const selected = new Set(groups);
  return {
    rows: groups.flatMap(edit => [...edit.rows]),
    take() {
      if (!slot || outgoing.get(state) !== slot) return;
      for (let index = slot.queue.length - 1; index >= 0; index--) {
        if (!selected.has(slot.queue[index]!)) continue;
        slot.queue.splice(index, 1);
        if (index !== 0) continue;
        if (slot.retry !== null) clearTimeout(slot.retry);
        slot.retry = null;
        slot.flight = null;
        slot.refused = false;
      }
    },
  };
}


/** 🧭️ Where each pending edit stands in the order it was made. */
export function madeOrder(state: ArtifactState): (row: MutationEnvelope) => number {
  const made = new Map(state.pendingMutations.map((row, at) => [row, at]));
  return (row) => made.get(row) ?? -1;
}

/** 🚧️ The place of the oldest group that will be sent: single edits made after it wait behind it. `Infinity` without one, or
 * while it is kept unsent, so that only edits depending on it wait. */
export function atomicHubBarrier(state: ArtifactState, madeAt: (row: MutationEnvelope) => number): number {
  const slot = outgoing.get(state), group = slot?.queue[0];
  if (!slot || !group || slot.refused || group.rows.some(row => state.exactLocalEnvelopes.get(row)?.envelope.actor !== state.actor)) return Number.POSITIVE_INFINITY;
  const at = madeAt(group.rows[0]!);
  return at < 0 ? Number.POSITIVE_INFINITY : at;
}

/** 🚿️ Sends the oldest group, verbatim and whole; `true` makes the ordinary outbox wait for it. A group the hub cannot take as
 * stored (authored by another hub actor, or closed on by the hub) stays stored and unsaved and is not sent, and only edits that
 * depend on it wait. Single edits made before the group, and dependencies still queued, go first. */
export function flushPendingAtomicHubGroup(state: ArtifactState): boolean {
  const slot = outgoing.get(state);
  const group = slot?.queue[0];
  if (!slot || !group) return false;
  const socket = state.socket;
  if (!socket || socket.readyState !== WebSocket.OPEN || !state.hubActorReady) return true;
  const exact = group.rows.map(row => state.exactLocalEnvelopes.get(row)!.envelope);
  if (slot.refused || exact.some(row => row.actor !== state.actor)) {
    if (state.status.writeFailure === undefined) setStatus(state, { writeFailure: { code: "hub-rejected" } });
    return false;
  }
  const queued = new Set(state.outbox.map(row => state.exactLocalEnvelopes.get(row)?.envelope.mutation_id ?? row.id));
  if (exact.some(row => row.dependencies.some(dependency => queued.has(dependency)))) return false;
  const madeAt = madeOrder(state), barrier = atomicHubBarrier(state, madeAt);
  if (state.outbox.some(row => madeAt(row) < barrier)) return false;
  if (slot.flight || slot.retry || state.pendingBatches.size > 0 || state.requiredTailFrontier || state.artifactBootstrap || state.artifactRebootstrapRequired) return true;
  const id = state.nextBatchId++;
  slot.flight = { id, socket };
  for (const part of group.parts) socket.send(encodeClientAtomicDocumentPart(BigInt(id), part));
  return true;
}
