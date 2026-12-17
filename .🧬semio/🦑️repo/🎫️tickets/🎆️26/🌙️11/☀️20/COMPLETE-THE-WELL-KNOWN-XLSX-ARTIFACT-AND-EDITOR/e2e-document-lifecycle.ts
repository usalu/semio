export interface LocalDocumentObservation {
  readonly id: string;
  readonly name: string;
  readonly persisted: boolean;
}

export type CatalogAdmission =
  | {readonly kind: "waiting"}
  | {readonly kind: "ambiguous"; readonly ids: readonly string[]}
  | {readonly kind: "kept"; readonly document: LocalDocumentObservation};

/** 📂 Identifies the one kept document created by the natural file open. */
export function catalogAdmission(
  before: readonly LocalDocumentObservation[],
  after: readonly LocalDocumentObservation[],
  name: string,
): CatalogAdmission {
  const prior = new Set(before.map(document => document.id));
  const candidates = after.filter(document => document.name === name && !prior.has(document.id));
  if (candidates.length > 1) return {kind: "ambiguous", ids: candidates.map(document => document.id)};
  const document = candidates[0];
  return document?.persisted ? {kind: "kept", document} : {kind: "waiting"};
}

/** 📁 Finds the exact catalog record even when its workbook is closed. */
export function catalogDocument(
  rows: readonly LocalDocumentObservation[],
  expected: LocalDocumentObservation,
): LocalDocumentObservation | null {
  const matching = rows.filter(document => document.id === expected.id);
  const document = matching[0];
  return matching.length === 1 && document?.name === expected.name ? document : null;
}

/** 🪪 Confirms the live owner has acknowledged persistence for the same catalog record. */
export function retainedCatalogDocument(
  rows: readonly LocalDocumentObservation[],
  expected: LocalDocumentObservation,
): LocalDocumentObservation | null {
  const document = catalogDocument(rows, expected);
  return document?.persisted ? document : null;
}

type FileTransfer = "open" | "save";
type FileTransferObservation = "pending" | "complete" | "failed";
const notices = {
  open: {complete: "file-opened", failed: ["load-failed", "load-cancelled", "file-open-failed", "open-cancelled"]},
  save: {complete: "file-saved", failed: ["file-save-failed", "file-save-cancelled", "file-save-history-active"]},
} as const;

/** 📬 Waits for the exact document's terminal shell notice, independently from browser delivery. */
export function fileTransferObservation(
  events: readonly string[],
  transfer: FileTransfer,
  name: string,
): FileTransferObservation {
  const spec = notices[transfer];
  const mentions = (code: string) => {
    const prefix = "shell.documentTransfer." + code + "|";
    return events.some(event => {
      if (!event.startsWith(prefix)) return false;
      const message = event.slice(prefix.length);
      const opening = /[“„]/u.exec(message);
      if (!opening) return false;
      const end = message.lastIndexOf(opening[0] === "“" ? "”" : "“");
      return end > opening.index && message.slice(opening.index + 1, end) === name;
    });
  };
  if (spec.failed.some(mentions)) return "failed";
  return mentions(spec.complete) ? "complete" : "pending";
}

/** 🪟 A later reopen requires both a matching terminal notice and at least one newly mounted window. */
export function reopenedWindows(
  before: readonly string[],
  after: readonly string[],
  events: readonly string[],
  name: string,
): readonly string[] | null {
  if (fileTransferObservation(events, "open", name) !== "complete") return null;
  const previous = new Set(before);
  const mounted = [...new Set(after.filter(id => !previous.has(id)))];
  return mounted.length > 0 ? mounted : null;
}
