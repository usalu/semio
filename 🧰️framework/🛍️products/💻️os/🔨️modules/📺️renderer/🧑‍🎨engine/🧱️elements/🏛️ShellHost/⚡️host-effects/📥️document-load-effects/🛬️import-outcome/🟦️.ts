import { equalDocumentArchives, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";

/** 🛬️ What an import did to the document, judged only after every operation it started has landed: an admitted operation
 * runs on, so the bytes read right after admission still show the old document. */
export async function importOutcomeV1(landings: readonly Promise<boolean>[], before: DocumentArchivePack | undefined, present: () => Promise<DocumentArchivePack | undefined>, feedbackOwned = () => false): Promise<"changed" | "unchanged" | "reported"> {
  const landed = await Promise.all(landings);
  if (before === undefined) return "changed";
  const after = await present();
  if (after === undefined || !equalDocumentArchives(before, after)) return "changed";
  return landed.every(Boolean) && !feedbackOwned() ? "unchanged" : "reported";
}
