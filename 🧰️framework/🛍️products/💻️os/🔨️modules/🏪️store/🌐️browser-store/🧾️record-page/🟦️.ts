import type { RecordKeyV1 } from "../🟦️.ts";

/** 📄️ Admits a finite IndexedDB page and a continuation inside its exact key prefix. */
export function requireBrowserRecordPageV1(prefix: RecordKeyV1, after: RecordKeyV1 | undefined, limit: number): void {
  if (!Number.isSafeInteger(limit) || limit < 1 || limit > 0xffff_ffff) {
    throw new RangeError("browser-store.record-page-limit");
  }
  if (after !== undefined && !prefix.every((part, index) => after[index] === part)) {
    throw new TypeError("browser-store.record-page-cursor");
  }
}
