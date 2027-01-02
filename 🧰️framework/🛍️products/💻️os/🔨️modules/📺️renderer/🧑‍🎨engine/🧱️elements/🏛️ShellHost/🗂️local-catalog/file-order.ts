import type { LocalDocument } from "@semio-tech/framework/config/mutations";

/** 🕰️ Orders saved files by newest admission, then by the catalog's ordinal document ID. */
export function compareLocalFileOrderV1(left: LocalDocument, right: LocalDocument): number {
  const age = right.admittedAtMs - left.admittedAtMs;
  if (age !== 0 || left.documentId === right.documentId) return age;
  const a = left.documentId;
  const b = right.documentId;
  for (let index = 0; index < Math.min(a.length, b.length);) {
    const first = a.codePointAt(index)!;
    const second = b.codePointAt(index)!;
    if (first !== second) return first - second;
    index += first > 0xffff ? 2 : 1;
  }
  return a.length - b.length;
}
