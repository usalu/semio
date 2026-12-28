import type { MutationEnvelope } from "@semio-tech/framework-replication";
import type { ArtifactState } from "../🧾️document-state/🟦️.ts";

export interface PeerStoredMessageV1 {
  readonly kind: "stored";
  readonly ids: readonly string[];
}

const peerCoverage = new WeakMap<readonly MutationEnvelope[], readonly string[]>();

/** 🧾️ Holds distinct peer mutations until storage acknowledges their exact IDs. */
export function notePeerEdits(state: Pick<ArtifactState, "peerEdits">, ids: readonly string[]): void {
  if (ids.length) state.peerEdits = [...new Set([...state.peerEdits, ...ids.filter(id => typeof id === "string" && id.length > 0)])];
}

/** 📸️ Binds the peer mutations visible before encoding to this archive's own coverage witness. */
export function coverPeerEdits(state: Pick<ArtifactState, "peerEdits">, covered: readonly MutationEnvelope[]): void {
  if (!peerCoverage.has(covered)) peerCoverage.set(covered, [...state.peerEdits]);
}

/** 📤️ Announces a successful archive write without acknowledging edits admitted during encoding or persistence. */
export function announceStoredPeerEdits(state: Pick<ArtifactState, "peerEdits"> & { readonly channel: Pick<BroadcastChannel, "postMessage"> }, covered: readonly MutationEnvelope[]): void {
  const ids = [...new Set([...covered.map(envelope => envelope.id), ...(peerCoverage.get(covered) ?? [])])];
  peerCoverage.delete(covered);
  if (!ids.length) return;
  const stored = new Set(ids);
  state.peerEdits = state.peerEdits.filter(id => !stored.has(id));
  const message: PeerStoredMessageV1 = { kind: "stored", ids };
  state.channel.postMessage(message);
}

/** 🤝️ Lets a follower release only its own covered mutations after the writing tab confirms their archive. */
export function releaseStoredPeerEdits(
  state: Pick<ArtifactState, "peerEdits" | "pendingMutations" | "followedPeer" | "follows">,
  ids: unknown,
  acknowledge: (covered: readonly MutationEnvelope[]) => void,
): void {
  if (!Array.isArray(ids) || !ids.length || ids.some(id => typeof id !== "string" || !id)) return;
  const stored = new Set<string>(ids);
  state.peerEdits = state.peerEdits.filter(id => !stored.has(id));
  if (!state.followedPeer && !state.follows()) return;
  const covered = state.pendingMutations.filter(envelope => stored.has(envelope.id));
  if (covered.length) acknowledge(covered);
}
