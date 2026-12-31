/** 🔏️ Reads an opaque archive only from its exact live plugin and document instance. */
import type { AppDocumentIdentity, DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { unthrottledPause } from "@semio-tech/framework/async/continuation";
import { DocumentArchiveFaultError } from "@semio-tech/framework/app-channel";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { shownSyncStatusV1 } from "../../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🚦️status.ts";

export type ArchiveOwnerEntryV1 = Readonly<{ documentId: string; session: Readonly<{ pluginId: string; instanceId: number }>; persistence: Readonly<{ writable: boolean }> }>;
export type ArchiveOwnerPluginV1 = Readonly<{
  readAppDocumentArchive?: (instanceId: number, signal?: AbortSignal) => Promise<DocumentArchivePack>;
  readAppDocumentIdentity?: (instanceId: number) => Promise<Pick<AppDocumentIdentity, "app_instance_id" | "parent_document_id">>;
}>;

/** 🚫️ Marks only the current writable folder's typed size refusal; other failures keep their existing handling. */
export function acceptArchiveSizeRefusalV1<Entry extends { persistence: Readonly<{ writable: boolean }>; status?: ArtifactSyncStatus; tooLarge?: boolean }>(
  error: unknown, entry: Entry, runtimeKey: string, sessions: ReadonlyMap<string, Entry>, publish: (status: ArtifactSyncStatus) => void, notice: () => void,
): boolean {
  if (!(error instanceof DocumentArchiveFaultError) || error.fault?.code !== "plugin.document-load.too-large") return false;
  if (sessions.get(runtimeKey) !== entry || !entry.persistence.writable) return true;
  const changed = entry.tooLarge !== true;
  entry.tooLarge = true;
  if (changed && entry.status !== undefined) publish(shownSyncStatusV1(entry.status, true));
  if (changed) notice();
  return true;
}

/** 🔏️ Reads the exact captured native owner. Closing may compare a non-writable attachment to its saved archive. */
export async function readOwnedDocumentArchiveV1(plugin: ArchiveOwnerPluginV1, entry: ArchiveOwnerEntryV1, runtimeKey: string, sessions: ReadonlyMap<string, ArchiveOwnerEntryV1>, current: () => boolean, signal?: AbortSignal, allowReadOnly = false): Promise<DocumentArchivePack | null> {
  if (!plugin.readAppDocumentArchive) throw new Error("document-backbone.archive-reader-unavailable");
  const { pluginId, instanceId } = entry.session;
  const readIdentity = plugin.readAppDocumentIdentity;
  if (!readIdentity) return null;
  const held = (): boolean => {
    if (signal?.aborted || !current() || sessions.get(runtimeKey) !== entry || (!allowReadOnly && !entry.persistence.writable)) return false;
    for (const [key, other] of sessions) if (key !== runtimeKey && other.session.pluginId === pluginId && other.session.instanceId === instanceId) return false;
    return true;
  };
  const owned = async (): Promise<boolean> => {
    if (!held()) return false;
    const identity = await readIdentity(instanceId);
    return held() && identity.app_instance_id === instanceId && identity.parent_document_id === entry.documentId;
  };
  if (!(await owned())) return null;
  const archive = await plugin.readAppDocumentArchive(instanceId, signal).catch(async (error: unknown) => {
    if (await owned()) throw error;
    return null;
  });
  return archive !== null && (await owned()) ? archive : null;
}

/** 🧮️ Verifies exact archive content in bounded turns without building a wire archive. */
export async function sameOwnedArchiveV1(left: DocumentArchivePack, right: DocumentArchivePack, signal: AbortSignal): Promise<boolean> {
  const sameBytes = async (before: DocumentArchivePack["parent_pack"], after: DocumentArchivePack["parent_pack"]) => {
    if (before.length !== after.length) return false;
    const batch = 1024 * 1024;
    for (let first = 0; first < before.length; first += batch) {
      signal.throwIfAborted();
      const end = Math.min(before.length, first + batch);
      for (let index = first; index < end; index++) if (before[index] !== after[index]) return false;
      if (end < before.length) await unthrottledPause(0);
    }
    return true;
  };
  if (left.members.length !== right.members.length || !await sameBytes(left.parent_pack, right.parent_pack) || !await sameBytes(left.parent_spr, right.parent_spr)) return false;
  type Reference = DocumentArchivePack["members"][number]["reference"];
  const sameReference = (before: Reference, after: Reference) => before.artifact_id === after.artifact_id && before.artifact_kind === after.artifact_kind && before.standard === after.standard && before.subset === after.subset;
  for (const [index, before] of left.members.entries()) {
    const after = right.members[index]!;
    if (before.ordinal !== after.ordinal || before.owner.slot !== after.owner.slot || before.owner.child_id !== after.owner.child_id || !sameReference(before.reference, after.reference) || !sameReference(before.owner.parent, after.owner.parent) || !await sameBytes(before.envelope_pack, after.envelope_pack)) return false;
  }
  signal.throwIfAborted();
  return true;
}
