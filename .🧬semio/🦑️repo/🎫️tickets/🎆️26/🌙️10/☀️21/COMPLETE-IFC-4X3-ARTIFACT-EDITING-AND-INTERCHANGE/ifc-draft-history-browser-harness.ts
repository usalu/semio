import { appendDraft, listDrafts, listDocuments, readDraft, type Draft, type DraftProgress } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-history.ts";
import { captureIfcDraft, ifcDraftStorageEncoding } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-store.ts";

export function append(id: string, head: number | null, draft: Draft, createdAtMs: number, signal?: AbortSignal, progress?: DraftProgress) {
  return appendDraft(id, head, draft, captureIfcDraft, createdAtMs, signal, ifcDraftStorageEncoding, progress);
}
export const list = listDrafts;
export const documents = listDocuments;
export function read(id: string, revision: number, signal?: AbortSignal) {
  return readDraft(id, revision, captureIfcDraft, signal, ifcDraftStorageEncoding);
}
