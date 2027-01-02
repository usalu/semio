import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "../../../../../../../🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
/** 🌐️ The data folder of a shell that runs without a server: the store worker's folder requests answered from browser storage.
 * One write is one transaction, so a crash leaves the previous archive whole. One tab at a time writes a document (Web Locks);
 * the others read it, follow its changes and take over once it lets go. A head of a newer format is neither read nor overwritten.
 * @see https://w3c.github.io/web-locks/ */

export const BROWSER_DATA_DIR = "/@browser";
export const BROWSER_DOCUMENT_FORMAT = 1;
export const BROWSER_DOCUMENT_CHANNEL = "semio-browser-documents";

export type BrowserDocumentHeadV1 = Readonly<{ key: string; path: string; documentId: string; format: number; bytes: number; savedAtMs: number; generation?: string; pendingPublication?: string; publicationState?: "prepared" | "pending" | "published" }>;
export type BrowserDocumentEventV1 = Readonly<{ kind: "renamed"; key: string; name: string; atMs: number } | { kind: "removed"; key: string; atMs: number }>;
export type BrowserDocumentListingV1 = BrowserDocumentHeadV1 & Readonly<{ name: string | null }>;
export type BrowserSavedCopyV1 = Readonly<{ head: BrowserDocumentHeadV1; archive: Uint8Array }>;
export const BROWSER_REMOVAL_PREFLIGHT_BYTES_V1 = 1024 * 1024;

function sameBrowserSavedHeadV1(head: BrowserDocumentHeadV1 | undefined, wanted: BrowserDocumentHeadV1): boolean {
  return head !== undefined && head.key === wanted.key && head.path === wanted.path && head.documentId === wanted.documentId
    && head.format === wanted.format && head.bytes === wanted.bytes && head.savedAtMs === wanted.savedAtMs
    && head.generation === wanted.generation && head.pendingPublication === wanted.pendingPublication && head.publicationState === wanted.publicationState;
}

/** ⚖️ A deletion applies only to the same stored head and exact archive observed before confirmation. */
export function sameBrowserSavedCopyV1(head: BrowserDocumentHeadV1 | undefined, archive: Uint8Array | undefined, expected: BrowserSavedCopyV1): boolean {
  return sameBrowserSavedHeadV1(head, expected.head) && archive !== undefined
    && archive.length === expected.archive.length && archive.every((byte, index) => byte === expected.archive[index]);
}

/** 🗄️ The storage port; `commit` and `remove` are each one atomic transaction. */
export type BrowserDocumentRecordsV1 = Readonly<{
  head(key: string): Promise<BrowserDocumentHeadV1 | undefined>;
  heads(): Promise<readonly BrowserDocumentHeadV1[]>;
  headPage?(prefix: string, after: string | null, limit: number): Promise<readonly BrowserDocumentHeadV1[]>;
  archive(key: string): Promise<Uint8Array | undefined>;
  commit(head: BrowserDocumentHeadV1, archive: Uint8Array): Promise<void>;
  commitIfAbsent?(head: BrowserDocumentHeadV1, archive: Uint8Array): Promise<boolean>;
  advancePublication?(key: string, generation: string, payload: string, state: "prepared" | "pending"): Promise<boolean>;
  remove(event: Extract<BrowserDocumentEventV1, { kind: "removed" }>): Promise<void>;
  removeIfUnchanged(event: Extract<BrowserDocumentEventV1, { kind: "removed" }>, expected: BrowserSavedCopyV1): Promise<boolean>;
  append(event: BrowserDocumentEventV1): Promise<void>;
  events(): Promise<readonly BrowserDocumentEventV1[]>;
}>;

export type BrowserDocumentMessageV1 = Readonly<{ kind: "changed"; key: string } | { kind: "writer"; key: string; client: string; writer: boolean } | { kind: "ask" }>;
export type BrowserDocumentChannelV1 = Readonly<{ post(message: BrowserDocumentMessageV1): void; listen(listener: (message: BrowserDocumentMessageV1) => void): () => void }>;
export type BrowserDocumentLocksV1 = Pick<LockManager, "request">;

export type BrowserFolderPortsV1 = Readonly<{ records: BrowserDocumentRecordsV1; locks: BrowserDocumentLocksV1 | undefined; channel: BrowserDocumentChannelV1; now: () => number; forget?: (key: string) => Promise<unknown>; reclaim?: () => Promise<unknown> }>;

export function isBrowserFolderPathV1(path: string): boolean {
  return path === BROWSER_DATA_DIR || path.startsWith(`${BROWSER_DATA_DIR}/`);
}

export function browserDocumentKeyV1(path: string, documentId: string): string {
  return `${path}\n${documentId}`;
}

/** 🧷️ The permanent holder of a saved document's images in the browser blob store. */
export function browserBlobHolderV1(key: string): string {
  return `browser-document:${key}`;
}

/** 📋️ The documents of one folder, newest first, each with the name its events fold to. */
export function browserDocumentListV1(heads: readonly BrowserDocumentHeadV1[], events: readonly BrowserDocumentEventV1[], path: string): readonly BrowserDocumentListingV1[] {
  const names = new Map<string, string>();
  for (const event of events) if (event.kind === "renamed") names.set(event.key, event.name); else names.delete(event.key);
  return heads
    .filter((head) => head.path === path)
    .map((head) => ({ ...head, name: names.get(head.key) ?? null }))
    .sort((left, right) => right.savedAtMs - left.savedAtMs || left.key.localeCompare(right.key));
}

const errorName = (error: unknown): string => (error as { name?: string } | null)?.name ?? "";
const refusal = (error: unknown): Response => new Response(null, { status: errorName(error) === "QuotaExceededError" ? 507 : errorName(error) === "VersionError" ? 409 : 500 });

export function browserFolderV1({ records, locks, channel, now, forget, reclaim }: BrowserFolderPortsV1) {
  const removing = new Set<string>();
  const held = new Map<string, () => void>(), claiming = new Map<string, Promise<boolean>>(), clients = new Map<string, Map<string, boolean | undefined>>(), watchers = new Map<string, Set<() => void>>();

  const announce = (key: string, client: string, writer: boolean): void => {
    let known = clients.get(key);
    if (!known) clients.set(key, (known = new Map()));
    if (known.get(client) === writer) return;
    known.set(client, writer);
    channel.post({ kind: "writer", key, client, writer });
  };

  const waiting = new Map<string, AbortController>();
  const queue = (key: string): void => {
    if (!locks || waiting.has(key)) return;
    const abort = new AbortController();
    waiting.set(key, abort);
    void locks.request(`${BROWSER_DOCUMENT_CHANNEL}:${key}`, { signal: abort.signal }, () =>
      new Promise<void>((release) => {
        waiting.delete(key);
        held.set(key, release);
        for (const client of clients.get(key)?.keys() ?? []) announce(key, client, true);
        for (const listener of watchers.get(key) ?? []) listener();
      }),
    ).catch(() => {});
  };

  const lock = (key: string): Promise<boolean> => {
    if (held.has(key) || !locks) return Promise.resolve(true);
    let pending = claiming.get(key);
    if (pending) return pending;
    pending = new Promise<boolean>((resolve) => {
      void locks.request(`${BROWSER_DOCUMENT_CHANNEL}:${key}`, { ifAvailable: true }, (granted) => {
        if (!granted) return resolve(false);
        return new Promise<void>((release) => {
          held.set(key, release);
          resolve(true);
        });
      }).catch(() => resolve(false));
    }).finally(() => claiming.delete(key));
    claiming.set(key, pending);
    return pending;
  };

  /** 🧹️ On a full storage, what can be made again is dropped first and the write is tried once more. */
  const commit = (head: BrowserDocumentHeadV1, archive: Uint8Array): Promise<void> =>
    records.commit(head, archive).catch(async (error: unknown) => {
      if (errorName(error) !== "QuotaExceededError" || !reclaim) throw error;
      await reclaim().catch(() => {});
      await records.commit(head, archive);
    });

  const claim = async (key: string, client: string): Promise<boolean> => {
    if (removing.has(key)) { announce(key, client, false); queue(key); return false; }
    const writer = await lock(key);
    announce(key, client, writer);
    if (!writer) queue(key);
    return writer;
  };

  const unlock = (key: string): void => {
    held.get(key)?.();
    held.delete(key);
    channel.post({ kind: "changed", key });
  };

  const dropClaim = (key: string, client: string): void => {
    const known = clients.get(key);
    if (!known) return;
    known.delete(client);
    if (known.size) return;
    clients.delete(key);
    waiting.get(key)?.abort();
    waiting.delete(key);
    if (!removing.has(key) && held.has(key)) unlock(key);
  };

  channel.listen((message) => {
    if (message.kind === "changed") for (const listener of watchers.get(message.key) ?? []) listener();
    if (message.kind === "ask") for (const [key, known] of clients) for (const [client, writer] of known) if (writer !== undefined) channel.post({ kind: "writer", key, client, writer });
  });

  const completePublication = async (receipt: Pick<BrowserSavedCopyV1, "head">): Promise<boolean> => {
      const { key, path, documentId, generation, pendingPublication, publicationState } = receipt.head;
      if (!locks || !records.advancePublication || !generation || !pendingPublication || publicationState !== "pending" || !isBrowserFolderPathV1(path) || browserDocumentKeyV1(path, documentId) !== key || held.has(key) || claiming.has(key) || clients.has(key) || removing.has(key)) return false;
      removing.add(key);
      try {
        if (!(await lock(key))) return false;
        try {
          if (clients.has(key)) return false;
          const completed = await records.advancePublication(key, generation, pendingPublication, "pending");
          if (completed) channel.post({ kind: "changed", key });
          return completed;
        } finally { unlock(key); }
      } finally { removing.delete(key); }
  };

  return {
    claim,

    /** 👥️ Whether this client was told that another context writes the document, and that still holds. */
    follows: (key: string, client: string): boolean => !held.has(key) && clients.get(key)?.get(client) === false,

    /** 👂️ Every change and writer notice of the other contexts, the writers already known asked for again. */
    observe(listener: (message: BrowserDocumentMessageV1) => void): () => void {
      const stop = channel.listen(listener);
      channel.post({ kind: "ask" });
      return stop;
    },

    async request(url: string, init: Readonly<{ method?: string; body?: unknown }> | undefined, client: string): Promise<Response> {
      const parsed = new URL(url, "http://browser.invalid");
      const path = (parsed.searchParams.get("uri") ?? "").replace(/^folder:\/\//u, ""), documentId = parsed.searchParams.get("documentId") ?? "";
      if (!isBrowserFolderPathV1(path) || documentId === "") return new Response(null, { status: 400 });
      const key = browserDocumentKeyV1(path, documentId), shared = path === `${BROWSER_DATA_DIR}/os`;
      try {
        if ((await records.head(key))?.pendingPublication !== undefined) return new Response(null, { status: 423 });
        const writer = shared || (await claim(key, client));
        const head = await records.head(key);
        if (head?.pendingPublication !== undefined) { if (!shared) dropClaim(key, client); return new Response(null, { status: 423 }); }
        if (head && head.format > BROWSER_DOCUMENT_FORMAT) return new Response(null, { status: 409 });
        if (init?.method === "PUT") {
          if (!writer) return new Response(null, { status: 423 });
          const archive = new Uint8Array(init.body as ArrayBuffer).slice();
          await commit({ key, path, documentId, format: BROWSER_DOCUMENT_FORMAT, bytes: archive.byteLength, savedAtMs: now(), ...(head?.publicationState === "published" && head.generation ? { generation: head.generation, publicationState: "published" as const } : {}) }, archive);
          channel.post({ kind: "changed", key });
          return new Response(null, { status: 200 });
        }
        if (!head) return new Response(null, { status: 204 });
        const archive = await records.archive(key);
        return archive ? new Response(archive.slice(), { status: 200 }) : new Response(null, { status: 500 });
      } catch (error) {
        console.error("[browser-folder] request failed", key, error);
        return refusal(error);
      }
    },

    /** 🚪️ This context closed the document and hands the writing on. */
    release(key: string): void {
      clients.delete(key);
      waiting.get(key)?.abort();
      waiting.delete(key);
      if (held.has(key)) unlock(key);
    },

    watch(key: string, listener: () => void): () => void {
      let set = watchers.get(key);
      if (!set) watchers.set(key, (set = new Set()));
      set.add(listener);
      return () => void set.delete(listener);
    },

    async list(path: string): Promise<readonly BrowserDocumentListingV1[]> {
      return browserDocumentListV1(await records.heads(), await records.events(), path);
    },

    /** 🕰️ The durable saved timestamp, read without the archive or writer ownership. */
    async changedAt(key: string): Promise<number | null> {
      const head = await records.head(key);
      if (!head || head.key !== key || head.format !== BROWSER_DOCUMENT_FORMAT) return null;
      return Number.isSafeInteger(head.savedAtMs) && head.savedAtMs > 0 ? head.savedAtMs : null;
    },

    read(key: string): Promise<Uint8Array | undefined> {
      return records.archive(key);
    },

    async rename(key: string, name: string): Promise<void> {
      await records.append({ kind: "renamed", key, name, atMs: now() });
      channel.post({ kind: "changed", key });
    },

    /** 🔎 Captures only a small, well-formed copy for a later conditional removal. */
    async captureSavedCopy(key: string): Promise<BrowserSavedCopyV1 | null> {
      if (!locks) return null;
      const head = await records.head(key);
      if (!head || head.key !== key || !isBrowserFolderPathV1(head.path) || head.format !== BROWSER_DOCUMENT_FORMAT || head.bytes > BROWSER_REMOVAL_PREFLIGHT_BYTES_V1) return null;
      const archive = await records.archive(key);
      return archive && archive.length === head.bytes ? { head, archive: archive.slice() } : null;
    },

    /** 🛡️ Deletes only the captured bytes, under an exclusive lock after all local clients leave. */
    async removeSavedCopy(expected: BrowserSavedCopyV1): Promise<boolean> {
      const key = expected.head.key;
      if (!locks || held.has(key) || claiming.has(key) || clients.has(key) || removing.has(key) || expected.archive.length > BROWSER_REMOVAL_PREFLIGHT_BYTES_V1) return false;
      removing.add(key);
      try {
        if (!(await lock(key))) return false;
        try {
          if (clients.has(key)) return false;
          const removed = await records.removeIfUnchanged({ kind: "removed", key, atMs: now() }, expected);
          if (removed) {
            await forget?.(key).catch((error: unknown) => console.warn("[browser-folder] removed copy cleanup failed", error));
            channel.post({ kind: "changed", key });
          }
          return removed;
        } finally { unlock(key); }
      } finally { removing.delete(key); }
    },

    /** 📥️ Reserves and verifies a fresh archive under its exclusive document lock. */
    async admitFresh(path: string, documentId: string, archive: Uint8Array, signal: AbortSignal, verify: () => Promise<void>, pendingPublication?: string): Promise<BrowserSavedCopyV1 | null> {
      signal.throwIfAborted();
      if (!locks || !records.commitIfAbsent || !isBrowserFolderPathV1(path) || !documentId || archive.byteLength > DOCUMENT_ARCHIVE_MAXIMUM_BYTES || path === BROWSER_DATA_DIR + "/os" || pendingPublication !== undefined && (!records.advancePublication || !pendingPublication || new TextEncoder().encode(pendingPublication).length > 16384)) return null;
      const key = browserDocumentKeyV1(path, documentId);
      if (held.has(key) || claiming.has(key) || clients.has(key) || removing.has(key)) return null;
      removing.add(key);
      try {
        if (!(await lock(key))) return null;
        try {
          if (clients.has(key)) return null;
          await verify();
          signal.throwIfAborted();
          const bytes = archive.slice();
          const head: BrowserDocumentHeadV1 = { key, path, documentId, format: BROWSER_DOCUMENT_FORMAT, bytes: bytes.length, savedAtMs: now(), generation: crypto.randomUUID(), ...(pendingPublication === undefined ? {} : { pendingPublication, publicationState: "prepared" as const }) };
          let receipt: BrowserSavedCopyV1 = { head, archive: bytes };
          if (!await records.commitIfAbsent(head, bytes)) return null;
          try {
            signal.throwIfAborted();
            const storedHead = await records.head(key), storedBytes = await records.archive(key);
            if (!sameBrowserSavedCopyV1(storedHead, storedBytes, receipt)) throw new Error("browser-folder.admission-readback-mismatch");
            signal.throwIfAborted();
            await verify();
            signal.throwIfAborted();
            if (pendingPublication !== undefined) {
              if (!await records.advancePublication!(key, head.generation!, pendingPublication, "prepared")) throw new Error("browser-folder.publication-transition-refused");
              receipt = { head: { ...head, publicationState: "pending" }, archive: bytes };
            }
          } catch (error) {
            try {
              if (!await records.removeIfUnchanged({ kind: "removed", key, atMs: now() }, receipt)) throw new Error("browser-folder.admission-cleanup-refused");
              channel.post({ kind: "changed", key });
            } catch (cleanup) { throw new AggregateError([error, cleanup], "browser-folder.admission-cleanup-failed"); }
            throw error;
          }
          channel.post({ kind: "changed", key });
          return { head: { ...receipt.head }, archive: bytes.slice() };
        } finally { unlock(key); }
      } finally { removing.delete(key); }
    },

    /** 🧹️ Reclaims one bounded page of abandoned prepared archives without waiting for active owners. */
    async cleanupPrepared(pathPrefix: string, after: string | null, limit: number, signal: AbortSignal): Promise<Readonly<{ examined: number; removed: number; next: string | null }>> {
      signal.throwIfAborted();
      if (!locks || !records.headPage) throw new Error("browser-folder.cleanup-unavailable");
      if (!isBrowserFolderPathV1(pathPrefix) || !Number.isInteger(limit) || limit < 1 || limit > 128) throw new Error("browser-folder.cleanup-invalid");
      const prefix = pathPrefix.replace(/\/+$/u, ""), page = await records.headPage(prefix, after, limit);
      let removed = 0;
      for (const head of page) {
        signal.throwIfAborted();
        const { key, path, documentId, generation, pendingPublication, publicationState } = head;
        if (typeof key !== "string" || typeof path !== "string" || typeof documentId !== "string" || !Number.isSafeInteger(head.bytes) || head.bytes < 0 || head.bytes > DOCUMENT_ARCHIVE_MAXIMUM_BYTES || head.format !== BROWSER_DOCUMENT_FORMAT || !(path === prefix || path.startsWith(prefix + "/")) || publicationState !== "prepared" || !generation || !pendingPublication || browserDocumentKeyV1(path, documentId) !== key || held.has(key) || claiming.has(key) || clients.has(key) || removing.has(key)) continue;
        removing.add(key);
        try {
          if (!(await lock(key))) continue;
          try {
            signal.throwIfAborted();
            if (clients.has(key) || !sameBrowserSavedHeadV1(await records.head(key), head)) continue;
            const archive = await records.archive(key);
            signal.throwIfAborted();
            if (archive && await records.removeIfUnchanged({ kind: "removed", key, atMs: now() }, { head, archive })) {
              removed++;
              channel.post({ kind: "changed", key });
            }
          } finally { unlock(key); }
        } finally { removing.delete(key); }
      }
      return { examined: page.length, removed, next: page.length === limit ? page[page.length - 1]!.key : null };
    },

    /** 🧾️ Reads the exact scoped pending publication for one freshly admitted artifact. */
    async pendingPublication(path: string, documentId: string): Promise<BrowserDocumentHeadV1 | null> {
      if (!isBrowserFolderPathV1(path) || !documentId) return null;
      const key = browserDocumentKeyV1(path, documentId);
      const head = await records.head(key);
      return head?.key === key && head.path === path && head.documentId === documentId && head.format === BROWSER_DOCUMENT_FORMAT
        && head.publicationState === "pending" && !!head.pendingPublication && !!head.generation ? head : null;
    },

    /** 🔎️ Reads generated archives ready for recovery in bounded pages under the requested folder. */
    async *pendingPublications(pathPrefix: string, signal?: AbortSignal): AsyncGenerator<BrowserDocumentHeadV1> {
      if (!isBrowserFolderPathV1(pathPrefix)) return;
      if (!records.headPage) throw new Error("browser-folder.publication-scan-unavailable");
      const prefix = pathPrefix.replace(/\/+$/u, "");
      const limit = 32;
      let after: string | null = null;
      do {
        signal?.throwIfAborted();
        const page = await records.headPage(prefix, after, limit);
        for (const head of page) {
          signal?.throwIfAborted();
          if ((head.path === prefix || head.path.startsWith(prefix + "/")) && head.format === BROWSER_DOCUMENT_FORMAT
            && head.publicationState === "pending" && !!head.pendingPublication && !!head.generation && browserDocumentKeyV1(head.path, head.documentId) === head.key) yield head;
        }
        after = page.length === limit ? page[page.length - 1]!.key : null;
      } while (after !== null);
    },

    /** ✅️ Acknowledges only the exact pending generation after catalog publication. */
    completePublication,

    /** 🤝️ Serializes publication and recognizes a previously completed exact generation. */
    async publishPending(path: string, documentId: string, generation: string, publish: (pendingHead: BrowserDocumentHeadV1) => Promise<boolean>, signal?: AbortSignal): Promise<boolean> {
      if (!locks || !records.advancePublication || !isBrowserFolderPathV1(path) || !documentId || !generation || signal?.aborted) return false;
      const key = browserDocumentKeyV1(path, documentId);
      let entered = false;
      try {
        return await locks.request(BROWSER_DOCUMENT_CHANNEL + ":publication:" + key, { ...(signal ? { signal } : {}) }, async granted => {
          if (!granted || signal?.aborted) return false;
          entered = true;
          const head = await records.head(key);
          if (signal?.aborted || !head || head.key !== key || head.path !== path || head.documentId !== documentId || head.format !== BROWSER_DOCUMENT_FORMAT || head.generation !== generation) return false;
          if (head.publicationState === "published" && head.pendingPublication === undefined) return true;
          if (head.publicationState !== "pending" || !head.pendingPublication) return false;
          if (!await publish(head)) return false;
          if (await completePublication({ head })) return true;
          const latest = await records.head(key);
          return !!latest && latest.key === key && latest.path === path && latest.documentId === documentId && latest.format === BROWSER_DOCUMENT_FORMAT && latest.generation === generation && latest.publicationState === "published" && latest.pendingPublication === undefined;
        });
      } catch (error) {
        if (!entered && signal?.aborted) return false;
        throw error;
      }
    },

    /** 🧾️ Compensates only the exact fresh archive named by its generation and bytes. */
    async removeFresh(receipt: BrowserSavedCopyV1): Promise<boolean> {
      const key = receipt.head.key;
      if (!locks || !receipt.head.generation || receipt.head.publicationState === "pending" || receipt.head.publicationState === "published" || !isBrowserFolderPathV1(receipt.head.path) || browserDocumentKeyV1(receipt.head.path, receipt.head.documentId) !== key || held.has(key) || claiming.has(key) || clients.has(key) || removing.has(key)) return false;
      removing.add(key);
      try {
        if (!(await lock(key))) return false;
        try {
          if (clients.has(key)) return false;
          const removed = await records.removeIfUnchanged({ kind: "removed", key, atMs: now() }, receipt);
          if (removed) channel.post({ kind: "changed", key });
          return removed;
        } finally { unlock(key); }
      } finally { removing.delete(key); }
    },

    /** 🗑️ Removes a document no other tab is writing; `false` when one is. */
    async remove(key: string): Promise<boolean> {
      if (removing.has(key)) return false;
      const mine = held.has(key);
      if (!(await lock(key))) return false;
      try {
        if ((await records.head(key))?.pendingPublication !== undefined) return false;
        await records.remove({ kind: "removed", key, atMs: now() });
        await forget?.(key);
      } finally {
        if (!mine) unlock(key);
      }
      return true;
    },
  };
}

export type BrowserFolderV1 = ReturnType<typeof browserFolderV1>;
