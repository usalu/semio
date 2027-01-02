import { createWriteStream, mkdirSync, renameSync, rmSync } from "node:fs";
import { dirname } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import type { ManifestV1 } from "../../🟦️.ts";

const manifestChunkChars = 64 * 1024;

export type SnapshotManifestRowV1 = readonly [path: string, entry: Readonly<ManifestV1["entries"][string]>];

/** 📋️ Reads the own entries in the same property order as the manifest JSON object. */
export function* snapshotManifestRowsV1(entries: ManifestV1["entries"]): Generator<SnapshotManifestRowV1> {
  for (const path in entries) {
    if (Object.hasOwn(entries, path)) yield [path, entries[path]!];
  }
}

function* closedManifestChunks(rows: Iterable<SnapshotManifestRowV1>): Generator<string> {
  let chunk = '{"version":1,"open":false,"entries":{';
  let separator = "";
  for (const [path, entry] of rows) {
    chunk += separator + JSON.stringify(path) + ":" + JSON.stringify(entry);
    separator = ",";
    if (chunk.length >= manifestChunkChars) {
      yield chunk;
      chunk = "";
    }
  }
  yield chunk + "}}";
}

/** 💾️ Writes rows in manifest property order through bounded chunks before replacing the open marker. */
export async function publishClosedSnapshotManifestV1(path: string, rows: Iterable<SnapshotManifestRowV1>, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  mkdirSync(dirname(path), { recursive: true });
  const provisional = `${path}.${process.pid}.publish.tmp`;
  try {
    const source = Readable.from(closedManifestChunks(rows), { objectMode: false });
    await pipeline(source, createWriteStream(provisional), { signal });
    signal?.throwIfAborted();
    renameSync(provisional, path);
  } catch (error) {
    if (signal?.aborted && error instanceof Error && error.name === "AbortError") signal.throwIfAborted();
    throw error;
  } finally {
    rmSync(provisional, { force: true });
  }
}
