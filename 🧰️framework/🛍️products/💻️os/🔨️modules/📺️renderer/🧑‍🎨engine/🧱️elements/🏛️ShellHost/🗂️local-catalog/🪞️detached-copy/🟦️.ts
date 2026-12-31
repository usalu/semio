/** 🪞️ A document whose identity another live instance already holds (an imported archive of a document that is still open) is a detached copy: saving it exports its own archive and never persists over the holder's lane. */
import { encodeDocumentArchiveBytes, type AppDocumentIdentity, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

export type DocumentHolderEntryV1 = Readonly<{ plugin: unknown; documentId: string; session: Readonly<{ instanceId: number }> }>;
export type DetachedArchivePluginV1 = Readonly<{
  readAppDocumentArchive?: (instanceId: number, signal?: AbortSignal) => Promise<DocumentArchivePack>;
  readAppDocumentIdentity?: (instanceId: number) => Promise<Pick<AppDocumentIdentity, "app_instance_id" | "parent_document_id">>;
}>;

/** 🔒️ Whether an attached session of any other instance holds `documentId`. */
export function documentHeldByAnotherInstanceV1(sessions: Iterable<DocumentHolderEntryV1>, plugin: unknown, instanceId: number, documentId: string): boolean {
  for (const entry of sessions) if (entry.documentId === documentId && !(entry.plugin === plugin && entry.session.instanceId === instanceId)) return true;
  return false;
}

/** 📖️ The instance's own archive bytes, or `null` when its identity changed while the archive was read. */
export async function readDetachedDocumentArchiveV1(plugin: DetachedArchivePluginV1, instanceId: number, documentId: string, signal: AbortSignal, current: () => boolean): Promise<Uint8Array | null> {
  const { readAppDocumentArchive, readAppDocumentIdentity } = plugin;
  if (!readAppDocumentArchive || !readAppDocumentIdentity) throw new Error("document-backbone.archive-reader-unavailable");
  const held = (): boolean => !signal.aborted && current();
  const owned = async (): Promise<boolean> => {
    if (!held()) return false;
    try {
      const identity = await readAppDocumentIdentity(instanceId);
      return held() && identity.app_instance_id === instanceId && identity.parent_document_id === documentId;
    } catch (error) {
      if (!held()) return false;
      throw error;
    }
  };
  if (!(await owned())) return null;
  const archive = await readAppDocumentArchive(instanceId, signal).catch(async (error: unknown) => {
    if (await owned()) throw error;
    return null;
  });
  return archive !== null && (await owned()) ? encodeDocumentArchiveBytes(archive) : null;
}
