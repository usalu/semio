/** 📦️ Content-addressed transport of the files an edit only names: images now, fonts with the same calls. A store holds chunks
 * of any number of documents by digest, so a file pasted between documents travels once.
 * @see https://github.com/BLAKE3-team/BLAKE3-specs */
import { blake3Hex } from "../🔏️hash/🟦️.ts";
import { CONTENT_PARALLEL_CHUNKS, CONTENT_UNREFERENCED_GRACE_MS, ContentFault, contentChunkCount, contentChunkLength, contentRetryDelayMs, parseContentReference, type ContentChunk, type ContentMediaType, type ContentProgress, type ContentReference } from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";

/** 📤️ Anything chunks can be taken from: this device's store, a peer relay or the hub. */
export type ContentSource = Readonly<{ getChunk(reference: ContentReference, ordinal: number, signal?: AbortSignal): Promise<ContentChunk | undefined> }>;
/** 📥️ Anything chunks can be given to; `missing` is what makes a transfer resumable. */
export type ContentSink = Readonly<{ missing(reference: ContentReference): Promise<number[]>; putChunk(reference: ContentReference, ordinal: number, chunk: ContentChunk): Promise<void> }>;
export type ContentStore = ContentSource &
  ContentSink &
  Readonly<{
    read(reference: ContentReference): Promise<Uint8Array | undefined>;
    keep(owner: string, references: readonly ContentReference[]): Promise<void>;
    collect(): Promise<string[]>;
    subscribe(arrived: (digest: string) => void): () => void;
  }>;
export type ContentTransfer = Readonly<{ state: "complete" | "waiting"; progress: ContentProgress }>;
export type ContentTransferOptions = Readonly<{ signal?: AbortSignal; onProgress?: (progress: ContentProgress) => void }>;

/** 🔏️ BLAKE3 of `bytes` as lower case hex, the one content hash of every store. */
export async function contentDigest(bytes: Uint8Array): Promise<string> {
  return blake3Hex(bytes);
}

type Entry = { byteSize: number; chunks: (Uint8Array | undefined)[]; complete: boolean; unreferencedSince: number };

/** 🧠️ The store in memory: the behaviour every persisted store has to reproduce. */
export function memoryContentStore(now: () => number = Date.now): ContentStore {
  const entries = new Map<string, Entry>(), owners = new Map<string, Set<string>>(), listeners = new Set<(digest: string) => void>();
  const referenced = (digest: string) => [...owners.values()].some(set => set.has(digest));
  const found = (reference: ContentReference): Entry | undefined => {
    const entry = entries.get(parseContentReference(reference).digest);
    if (entry && entry.byteSize !== reference.byteSize) throw new ContentFault("content.damaged");
    return entry;
  };
  const joined = (entry: Entry): Uint8Array => {
    const bytes = new Uint8Array(entry.byteSize);
    let at = 0;
    for (const chunk of entry.chunks) {
      bytes.set(chunk!, at);
      at += chunk!.byteLength;
    }
    return bytes;
  };
  return {
    async missing(reference) {
      const entry = found(reference);
      return Array.from({ length: contentChunkCount(reference.byteSize) }, (_, ordinal) => ordinal).filter(ordinal => !entry?.chunks[ordinal]);
    },
    async getChunk(reference, ordinal) {
      contentChunkLength(reference.byteSize, ordinal);
      const bytes = found(reference)?.chunks[ordinal];
      return bytes && { bytes: bytes.slice(), digest: await contentDigest(bytes) };
    },
    async putChunk(reference, ordinal, chunk) {
      const length = contentChunkLength(reference.byteSize, ordinal), bytes = chunk.bytes.slice();
      if (bytes.byteLength !== length || (await contentDigest(bytes)) !== chunk.digest) throw new ContentFault("content.damaged");
      let entry = found(reference);
      if (!entry) entries.set(reference.digest, (entry = { byteSize: reference.byteSize, chunks: new Array(contentChunkCount(reference.byteSize)), complete: false, unreferencedSince: now() }));
      if (entry.complete) return;
      entry.chunks[ordinal] = bytes;
      entry.unreferencedSince = now();
      if (entry.chunks.includes(undefined)) return;
      const digest = await contentDigest(joined(entry));
      if (entry.complete) return;
      if (digest !== reference.digest) {
        entries.delete(reference.digest);
        throw new ContentFault("content.damaged");
      }
      entry.complete = true;
      for (const arrived of listeners) arrived(reference.digest);
    },
    async read(reference) {
      const entry = found(reference);
      return entry?.complete ? joined(entry) : undefined;
    },
    async keep(owner, references) {
      const next = new Set(references.map(reference => parseContentReference(reference).digest)), before = owners.get(owner) ?? new Set<string>();
      owners.set(owner, next);
      for (const digest of before) {
        const entry = entries.get(digest);
        if (entry && !next.has(digest) && !referenced(digest)) entry.unreferencedSince = now();
      }
    },
    async collect() {
      const collected = [...entries].filter(([digest, entry]) => !referenced(digest) && now() - entry.unreferencedSince >= CONTENT_UNREFERENCED_GRACE_MS).map(([digest]) => digest);
      for (const digest of collected) entries.delete(digest);
      return collected.sort();
    },
    subscribe(arrived) {
      listeners.add(arrived);
      return () => void listeners.delete(arrived);
    },
  };
}

/** 🌱️ Stores an original file on this device before any edit names it, and answers the reference the edit carries. */
export async function ingestContent(store: ContentSink, bytes: Uint8Array, mediaType: ContentMediaType, options: ContentTransferOptions = {}): Promise<ContentReference> {
  const reference = parseContentReference({ digest: await contentDigest(bytes), byteSize: bytes.byteLength, mediaType });
  const missing = await store.missing(reference), total = contentChunkCount(reference.byteSize);
  let completed = total - missing.length, completedBytes = reference.byteSize - missing.reduce((sum, ordinal) => sum + contentChunkLength(reference.byteSize, ordinal), 0);
  for (const ordinal of missing) {
    options.signal?.throwIfAborted();
    const chunk = bytes.subarray(ordinal * contentChunkLength(reference.byteSize, 0), ordinal * contentChunkLength(reference.byteSize, 0) + contentChunkLength(reference.byteSize, ordinal));
    await store.putChunk(reference, ordinal, { bytes: chunk, digest: await contentDigest(chunk) });
    completedBytes += chunk.byteLength;
    options.onProgress?.({ completed: ++completed, total, completedBytes, totalBytes: reference.byteSize });
  }
  return reference;
}

/** 🚚️ Moves the chunks the sink still misses, a few at a time. `waiting` means the source does not have all of them yet; calling
 * again continues where this call stopped, and an upload and a download are the same call with the ends swapped. */
export async function transferContent(source: ContentSource, sink: ContentSink, reference: ContentReference, options: ContentTransferOptions = {}): Promise<ContentTransfer> {
  const queue = await sink.missing(parseContentReference(reference)), total = contentChunkCount(reference.byteSize);
  let completed = total - queue.length, completedBytes = reference.byteSize - queue.reduce((sum, ordinal) => sum + contentChunkLength(reference.byteSize, ordinal), 0), waiting = false;
  const progress = (): ContentProgress => ({ completed, total, completedBytes, totalBytes: reference.byteSize });
  options.onProgress?.(progress());
  const worker = async () => {
    while (queue.length > 0 && !waiting) {
      options.signal?.throwIfAborted();
      const ordinal = queue.shift()!, chunk = await source.getChunk(reference, ordinal, options.signal);
      if (!chunk) {
        waiting = true;
        return;
      }
      await sink.putChunk(reference, ordinal, chunk);
      completed += 1;
      completedBytes += chunk.bytes.byteLength;
      options.onProgress?.(progress());
    }
  };
  await Promise.all(Array.from({ length: CONTENT_PARALLEL_CHUNKS }, worker));
  return { state: waiting ? "waiting" : "complete", progress: progress() };
}

/** 🔁️ Asks until the content is there or the caller gives up, pausing longer after each empty answer. */
export async function awaitContent(source: ContentSource, sink: ContentSink, reference: ContentReference, options: ContentTransferOptions & Readonly<{ pause?: (milliseconds: number, signal?: AbortSignal) => Promise<void> }> = {}): Promise<ContentProgress> {
  const pause = options.pause ?? ((milliseconds: number) => new Promise<void>(resolve => setTimeout(resolve, milliseconds)));
  for (let attempt = 0; ; attempt++) {
    options.signal?.throwIfAborted();
    const transfer = await transferContent(source, sink, reference, options);
    if (transfer.state === "complete") return transfer.progress;
    await pause(contentRetryDelayMs(attempt), options.signal);
  }
}

/** 🕸️ Every content reference inside the given values. Hand it the current document together with every retained edit,
 * forward and inverse, so that what any version or undo step names stays. */
export function referencedContent(values: Iterable<unknown>): ContentReference[] {
  const found = new Map<string, ContentReference>(), open: unknown[] = [...values];
  while (open.length > 0) {
    const value = open.pop();
    if (typeof value !== "object" || value === null || ArrayBuffer.isView(value)) continue;
    const row = value as Record<string, unknown>;
    if (typeof row.digest === "string" && typeof row.byteSize === "number" && typeof row.mediaType === "string") {
      found.set(row.digest, parseContentReference(row));
      continue;
    }
    for (const child of Object.values(row)) open.push(child);
  }
  return [...found.values()].sort((left, right) => (left.digest < right.digest ? -1 : 1));
}
