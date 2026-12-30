/** 📲 Requires evidence of a newly committed and visibly replaced document. */
export function switchedDocumentV1(row: { before: number; after: number | null; cover: boolean; previous: string | null; current: string | null }): boolean {
  return Number.isSafeInteger(row.before) && row.before >= 0 && row.after !== null && Number.isSafeInteger(row.after) && row.after > row.before && !row.cover && !!row.previous && !!row.current && row.previous !== row.current;
}
