/** 🪞️ A document whose identity another live instance already holds (an imported archive of a document that is still open) is a detached copy: saving it exports its own archive and never persists over the holder's lane. */
import { encodeDocumentArchiveBytes, type AppDocumentIdentity, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

export type DocumentHolderEntryV1 = Readonly<{ plugin: unknown; documentId: string; session: Readonly<{ instanceId: number }> }>;
export type DetachedArchivePluginV1 = Readonly<{
  readAppDocumentArchive?: (instanceId: number) => Promise<DocumentArchivePack>;
  readAppDocumentIdentity?: (instanceId: number) => Promise<Pick<AppDocumentIdentity, "app_instance_id" | "parent_document_id">>;
}>;

/** 🔒️ Whether an attached session of any other instance holds `documentId`. */
export function documentHeldByAnotherInstanceV1(sessions: Iterable<DocumentHolderEntryV1>, plugin: unknown, instanceId: number, documentId: string): boolean {
  for (const entry of sessions) if (entry.documentId === documentId && !(entry.plugin === plugin && entry.session.instanceId === instanceId)) return true;
  return false;
}

/** 📖️ The instance's own archive bytes, or `null` when its identity changed while the archive was read. */
export async function readDetachedDocumentArchiveV1(plugin: DetachedArchivePluginV1, instanceId: number, documentId: string): Promise<Uint8Array | null> {
  const { readAppDocumentArchive, readAppDocumentIdentity } = plugin;
  if (!readAppDocumentArchive || !readAppDocumentIdentity) throw new Error("document-backbone.archive-reader-unavailable");
  const owned = async (): Promise<boolean> => (await readAppDocumentIdentity(instanceId)).parent_document_id === documentId;
  if (!(await owned())) return null;
  const archive = encodeDocumentArchiveBytes(await readAppDocumentArchive(instanceId));
  return (await owned()) ? archive : null;
}
