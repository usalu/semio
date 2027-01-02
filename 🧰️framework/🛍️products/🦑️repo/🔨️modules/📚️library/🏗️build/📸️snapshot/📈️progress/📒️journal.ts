import { Buffer } from "node:buffer";
import { closeSync, createReadStream, fstatSync, openSync, readSync, writeFileSync } from "node:fs";
import inventory from "../📋️inventory/🔣️.json" with { type: "json" };

const maximumRecordBytes = inventory.definitions.Protocol.const.maximumRecordBytes;
export type SnapshotProgressRowV1 = readonly [file: string, fingerprint: string, hash: string | null, written: string];

function parseRow(text: string): SnapshotProgressRowV1 | undefined {
  try {
    const row: unknown = JSON.parse(text);
    if (!Array.isArray(row) || row.length !== 4) return undefined;
    const [file, fingerprint, hash, written] = row;
    if (typeof file !== "string" || typeof fingerprint !== "string" || typeof written !== "string" || (hash !== null && typeof hash !== "string")) return undefined;
    if (/[:\\\0]/u.test(file) || file.split("/").some(part => part === "" || part === "." || part === "..")) return undefined;
    return [file, fingerprint, hash, written];
  } catch {
    return undefined;
  }
}

/** 🧾️ Reads complete, bounded journal rows in wire order and closes the stream when the consumer stops. */
export async function* snapshotProgressRowsV1(path: string, signal?: AbortSignal): AsyncGenerator<SnapshotProgressRowV1> {
  const parts: string[] = [];
  let extent = 0;
  const append = (part: string) => {
    if (!part || extent > maximumRecordBytes) return;
    extent += Buffer.byteLength(part);
    if (extent > maximumRecordBytes) parts.length = 0;
    else parts.push(part);
  };
  const take = (): SnapshotProgressRowV1 | undefined => {
    const row = parts.length ? parseRow(parts.join("")) : undefined;
    parts.length = 0;
    extent = 0;
    return row;
  };
  signal?.throwIfAborted();
  try {
    for await (const chunk of createReadStream(path, { encoding: "utf8", signal })) {
      signal?.throwIfAborted();
      let start = 0, end: number;
      while ((end = chunk.indexOf("\n", start)) !== -1) {
        append(chunk.slice(start, end));
        const row = take();
        if (row) {
          yield row;
          signal?.throwIfAborted();
        }
        start = end + 1;
      }
      append(chunk.slice(start));
    }
    const last = take();
    if (last) yield last;
    signal?.throwIfAborted();
  } catch (error) {
    signal?.throwIfAborted();
    throw error;
  }
}

/** 📬️ Passes each journal row to the capture owner without retaining the journal in memory. */
export async function snapshotReplayProgressV1(path: string, receive: (row: SnapshotProgressRowV1) => void, signal?: AbortSignal): Promise<boolean> {
  const rows = snapshotProgressRowsV1(path, signal);
  try {
    for (;;) {
      const next = await rows.next().catch((error: NodeJS.ErrnoException) => {
        signal?.throwIfAborted();
        if (error?.code === "ENOENT") return undefined;
        throw error;
      });
      if (next === undefined) return false;
      if (next.done) return true;
      receive(next.value);
    }
  } finally {
    await rows.return(undefined);
  }
}

/** 📒️ Replays each bounded journal record in order, retaining the last valid record of each path. */
export async function snapshotProgressReadV1(path: string, signal?: AbortSignal): Promise<Readonly<{ entries: Record<string, [string, string | null]>; written: ReadonlyMap<string, string> }> | undefined> {
  const entries: Record<string, [string, string | null]> = Object.create(null);
  const written = new Map<string, string>();
  try {
    const read = await snapshotReplayProgressV1(path, ([file, fingerprint, hash, modified]) => {
      entries[file] = [fingerprint, hash];
      written.set(file, modified);
    }, signal);
    return read ? { entries, written } : undefined;
  } catch {
    signal?.throwIfAborted();
    return undefined;
  }
}

/** ✍️ Appends completed copies individually and releases the journal when a capture finishes or stops. */
export async function withSnapshotProgressJournalV1<Result>(path: string | undefined, run: (append?: (row: SnapshotProgressRowV1) => void) => Promise<Result>): Promise<Result> {
  if (path === undefined) return run();
  let fd: number | undefined;
  let closed = false;
  try {
    return await run(row => {
      if (closed) return;
      const record = JSON.stringify(row) + "\n";
      if (Buffer.byteLength(record) - 1 > maximumRecordBytes) return;
      if (fd === undefined) {
        fd = openSync(path, "a+");
        const size = fstatSync(fd).size;
        const tail = Buffer.alloc(1);
        if (size > 0 && readSync(fd, tail, 0, 1, size - 1) === 1 && tail[0] !== 10) writeFileSync(fd, "\n");
      }
      writeFileSync(fd, record);
    });
  } finally {
    closed = true;
    if (fd !== undefined) closeSync(fd);
  }
}
