/** 🏷️ The name of the second entry a stored document is kept under: `<documentId>.kept-<UTC day>`, numbered from the second on that day. @see ../🧪️tests/🟦️.ts */
export function keptDocumentIdV1(documentId: string, at: Date, ordinal: number): string {
  return `${documentId}.kept-${at.toISOString().slice(0, 10)}${ordinal > 1 ? `-${ordinal}` : ""}`;
}

/** 🔎️ Whether a folder entry is a kept one; its bytes are stored as they are, readable by a program or not. */
export function isKeptDocumentIdV1(documentId: string): boolean {
  return /\.kept-\d{4}-\d{2}-\d{2}(-\d+)?$/u.test(documentId);
}
