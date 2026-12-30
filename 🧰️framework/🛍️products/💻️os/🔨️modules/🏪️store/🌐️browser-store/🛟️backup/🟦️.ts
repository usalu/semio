import type {BrowserEntryV1, BrowserHeadV1} from "../🟦️.ts";
import {inspectIndexedRecordsV1} from "../🗄️indexed-db/📥️records/🟦️.ts";

export type BrowserBackupEntryV1 = Readonly<{id: string; name: string; changedAtMs: number; bytes: number}>;

/** 📋️ Lists live library entries and their committed head metadata without loading checkpoint bytes. */
export async function listBrowserBackupEntriesV1(): Promise<readonly BrowserBackupEntryV1[]> {
  return await inspectIndexedRecordsV1(["heads", "catalogue"], async records => {
    const [heads, entries] = await Promise.all([records.list("heads", []), records.list("catalogue", [])]);
    const catalogue = new Map(entries.map(({value}) => {const entry = value as BrowserEntryV1; return [entry.id, entry] as const;}));
    return heads.flatMap(({key, value}) => {
      const entry = catalogue.get(String(key[0])), head = value as BrowserHeadV1;
      return entry && !entry.deleted ? [{id: entry.id, name: entry.name, changedAtMs: head.savedAt, bytes: head.bytes}] : [];
    });
  }) ?? [];
}

/** 📦️ Returns the stored head checkpoint verbatim for recovery, including a checkpoint the editor cannot open. */
export function readBrowserBackupBytesV1(id: string): Promise<Uint8Array<ArrayBuffer> | null> {
  return inspectIndexedRecordsV1(["catalogue", "heads", "checkpoints"], async records => {
    const [entry, head] = await Promise.all([records.get("catalogue", [id]), records.get("heads", [id])]) as [BrowserEntryV1 | undefined, BrowserHeadV1 | undefined];
    if (!entry || entry.deleted || !head) return null;
    const checkpoint = await records.get("checkpoints", [id, head.revision]) as {bytes: Uint8Array<ArrayBuffer>} | undefined;
    return checkpoint?.bytes ?? null;
  });
}
