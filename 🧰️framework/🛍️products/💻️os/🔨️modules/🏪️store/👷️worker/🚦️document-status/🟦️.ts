/** 🚦️ What a document tells about itself: its sync status, its folder binding and the backbone it retains for an actor that is not reserved yet. A leaf every writer of that state imports. */
import { DOCUMENT_BACKBONE_RETENTION_LIMITS } from "@semio-tech/framework-replication";
import type { ArtifactActorConfig, PersistenceBinding, ArtifactSyncStatus, RemoteState } from "../../../../🟦️";
import { type ArtifactState, emitEvent } from "../🧾️document-state/🟦️.ts";
import { hubBinding } from "../🧩️actor-wire-helpers/🟦️.ts";

/** 🚦️ The one place `persisted` is derived. A folder document is saved only while nothing admitted awaits the folder, no write failed and the folder holds an archive (written or read); every other document keeps the value its owner reports. Callers never set `persisted` for a folder document. */
export function setStatus(state: ArtifactState, patch: Partial<ArtifactSyncStatus>): void {
  const merged = { ...state.status, ...patch };
  const folder = archiveBinding(state.config) !== null;
  const settled = state.pendingMutations.length === 0 && merged.writeFailure === undefined && state.folderCaptureUnsettled !== true;
  state.status = folder ? { ...merged, persisted: settled && state.folderArchive !== null } : hubBinding(state.config) !== null ? { ...merged, persisted: settled && state.frontier !== null } : merged;
  emitEvent(state, { kind: "status", ...state.status });
}

export function setRemote(state: ArtifactState, remote: RemoteState): void {
  setStatus(state, { remote });
}

export type ArchiveBinding = Extract<PersistenceBinding, { dataClass: "persistedLocalOnly" }>;

/** 🗄️ The binding whose whole archive the folder lane reads and writes: a folder, or this browser's own store. */
export function archiveBinding(config: ArtifactActorConfig): ArchiveBinding | null {
  return config.bindings.find((entry): entry is ArchiveBinding => entry.kind === "folder" || entry.kind === "browser") ?? null;
}

export function folderBinding(config: ArtifactActorConfig): Extract<PersistenceBinding, { kind: "folder", dataClass: "persistedLocalOnly" }> | null {
  const binding = config.bindings.find((entry): entry is Extract<PersistenceBinding, { kind: "folder", dataClass: "persistedLocalOnly" }> => entry.kind === "folder");
  return binding ?? null;
}

/** 🎭️ Whether this document's live lease runs it in a verified browser actor — its remote backbone then belongs to that
 * actor, never to the Shell's local instance, even before the child exists. */
export function documentAwaitsBrowserActor(state: ArtifactState): boolean {
  const lease = state.executionTargetLease;
  return lease !== null && lease.live && lease.fields().browserActor.kind === "closed-browser-actor";
}

/** 📥️ Keeps one remote backbone message for the actor child that is not reserved yet (the `Welcome` tail precedes the
 * admitting `Session`): before, it went to the Shell's local instance, so a document opened after edits showed only its
 * checkpoint — every edit since the last check-in was missing on screen although the hub held it (ticket 26/09/23 C10). */
export function retainBackboneBeforeBrowserActor(state: ArtifactState, message: Uint8Array): void {
  const pending = state.browserActorBackboneBeforeReservation;
  const bytes = pending.reduce((total, entry) => total + entry.byteLength, 0);
  if (pending.length >= DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages || message.byteLength > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes - bytes) throw new Error("document browser actor: pre-reservation backbone capacity");
  pending.push(message);
}
