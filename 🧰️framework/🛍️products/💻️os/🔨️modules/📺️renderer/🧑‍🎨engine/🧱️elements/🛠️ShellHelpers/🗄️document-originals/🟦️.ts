/** 🗄️ Where the originals of a document's pictures live. A hub document keeps them on its hub; a document only this browser
 * holds keeps them in the browser blob store, as byte files of verified chunks filed under the BLAKE3 address of the
 * original, each beside the working preview a canvas shows. Both are read back through the canvas original port, which also
 * answers the guest's document original reads.
 *
 * An original is named by the documents that kept or showed it. It is collected once none of them is saved in this browser
 * or open in a tab, after a grace period; one that no document ever named is kept.
 *
 * @see {@link https://w3c.github.io/web-locks/ Web Locks API} */
import { Blake3Hasher } from "@semio-tech/framework-hash";
import { BYTE_CHUNK_BYTES, byteFileUrl, byteLink, byteLinks, parseByteFileUrl, writeByteFile, type ByteReference } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { indexedDbDocumentRecordsV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import type { CanvasOriginalPort, CanvasOriginalRequest } from "../../📐️Canvas2dHost/📦️original-port/🟦️.ts";
import { isBrowserFolderPathV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

/** 📏️ The largest original a document keeps. */
export const DOCUMENT_ORIGINAL_MAXIMUM_BYTES = 64 * 1024 * 1024;
/** 📐️ Longest side of the working preview kept beside an original. */
export const DOCUMENT_PREVIEW_SIDE = 1024;
/** 🕰️ How long an original no document names any more is still kept. */
export const DOCUMENT_ORIGINAL_GRACE_MS = 7 * 24 * 60 * 60 * 1000;
/** 🕳️ The message of the refusal an absent original answers. */
export const DOCUMENT_ORIGINAL_MISSING = "canvas-original.missing";

export type DocumentOriginalControl = Readonly<{ signal: AbortSignal; progress: (done: number, total: number) => void; preview?: Uint8Array }>;
/** 🗄️ Keeps one original and answers its BLAKE3 address as 64 hex digits. */
export type DocumentOriginalKeeper = Readonly<{ keep(file: Blob, mediaType: string, control: DocumentOriginalControl): Promise<string> }>;
/** 🏘️ Which documents this browser still has: saved ones, open ones, and the claim an open document makes. */
export type DocumentOriginalOwners = Readonly<{ saved(): Promise<readonly string[]>; open(): Promise<readonly string[]>; claim(documentId: string): void }>;
export type DocumentOriginals = Readonly<{
  keeperFor(documentId: string | undefined): DocumentOriginalKeeper;
  portFor(documentId: string | undefined): CanvasOriginalPort;
  collect(signal?: AbortSignal): Promise<Readonly<{ deleted: number }>>;
}>;
type Store = Pick<BrowserBlobStore, "pin" | "hold" | "acknowledge" | "get" | "holders" | "collect">;

const ORIGINAL = "document-original:";
const PREVIEW = "document-preview:";
const NAMED = "document-original-of:";
const LOCK = "semio-original-document:";
const hex = (bytes: Uint8Array): string => Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");

const claimed = new Set<string>();
/** 🌐️ The saved documents of the browser data folder and the Web Locks every tab holds for its open ones. */
export const browserDocumentOriginalOwners: DocumentOriginalOwners = {
  saved: async () => (await indexedDbDocumentRecordsV1(globalThis.indexedDB).heads()).map((head) => head.documentId),
  open: async () => [...((await globalThis.navigator?.locks?.query())?.held ?? [])].flatMap(({ name }) => (name?.startsWith(LOCK) ? [name.slice(LOCK.length)] : [])),
  claim(documentId) {
    if (claimed.has(documentId)) return;
    claimed.add(documentId);
    void globalThis.navigator?.locks?.request(`${LOCK}${documentId}`, { mode: "shared" }, () => new Promise<never>(() => undefined));
  },
};

export function browserDocumentOriginals(
  open: () => Store = () => browserBlobStore({ factory: globalThis.indexedDB, storage: globalThis.navigator?.storage }),
  owners: DocumentOriginalOwners = browserDocumentOriginalOwners,
  now: () => number = Date.now,
): DocumentOriginals {
  let opened: Store | undefined;
  const store = (): Store => (opened ??= open());

  const chunksOf = async (file: ByteReference): Promise<readonly string[]> => {
    const root = byteLink(file);
    if (root === null) throw new Error(DOCUMENT_ORIGINAL_MISSING);
    if (root.kind === "chunk") return [root.hash];
    const node = await store().get(root.hash);
    const links = node && byteLinks(root, node.bytes);
    if (!links || links.some((link) => link.kind !== "chunk")) throw new Error(DOCUMENT_ORIGINAL_MISSING);
    return links.map((link) => link.hash);
  };

  const blobsOf = async (file: ByteReference): Promise<readonly string[]> => [file.root, ...(await chunksOf(file))];

  const filed = (names: readonly string[], prefix: string, address: string): ByteReference | null => {
    const holder = names.find((name) => name.startsWith(`${prefix}${address}:`));
    return holder === undefined ? null : parseByteFileUrl(holder.slice(prefix.length + address.length + 1));
  };

  const write = async (file: Blob, holder: string, signal: AbortSignal, progress: (done: number, total: number) => void, read: (window: Uint8Array) => void): Promise<Readonly<{ reference: ByteReference; written: readonly string[] }>> => {
    const written: string[] = [];
    const reference = await writeByteFile(
      file.size,
      async (from, to) => {
        const window = new Uint8Array(await file.slice(from, to).arrayBuffer());
        read(window);
        return window;
      },
      async (blobs) => {
        await store().pin(holder, blobs.map((blob) => ({ ...blob, mediaType: "application/octet-stream" })), { signal });
        written.push(...blobs.map((blob) => blob.hash));
      },
      { signal, progress },
    );
    signal.throwIfAborted();
    return { reference, written };
  };

  const name = async (documentId: string, address: string): Promise<void> => {
    owners.claim(documentId);
    const names = await store().holders();
    const tag = `${NAMED}${address}:${documentId}`;
    if (names.includes(tag)) return;
    for (const prefix of [ORIGINAL, PREVIEW]) {
      const file = filed(names, prefix, address);
      if (file !== null) await store().hold(tag, await blobsOf(file));
    }
  };

  const request = (hash: string, file: ByteReference, chunks: readonly string[]): CanvasOriginalRequest => {
    let held: { at: number; bytes: Uint8Array } | undefined;
    return {
      hash,
      length: file.byteSize,
      async read(offset, length, signal) {
        if (offset < 0 || length < 0 || offset + length > file.byteSize) throw new Error("canvas-original.invalid-page");
        const page = new Uint8Array(length);
        for (let copied = 0; copied < length; ) {
          signal.throwIfAborted();
          const at = Math.floor((offset + copied) / BYTE_CHUNK_BYTES);
          if (held?.at !== at) {
            const chunk = await store().get(chunks[at]!);
            if (!chunk) throw new Error(DOCUMENT_ORIGINAL_MISSING);
            held = { at, bytes: chunk.bytes };
          }
          const from = offset + copied - at * BYTE_CHUNK_BYTES;
          const part = held.bytes.subarray(from, from + length - copied);
          if (part.length === 0) throw new Error(DOCUMENT_ORIGINAL_MISSING);
          page.set(part, copied);
          copied += part.length;
        }
        return page;
      },
      cancel() {
        held = undefined;
      },
    };
  };

  return {
    keeperFor: (documentId) => ({
      async keep(file, _mediaType, { signal, progress, preview }) {
        if (file.size < 1 || file.size > DOCUMENT_ORIGINAL_MAXIMUM_BYTES) throw new Error("document-original.extent");
        if (documentId !== undefined) owners.claim(documentId);
        const pending = `original-pending:${crypto.randomUUID()}`;
        const hasher = new Blake3Hasher();
        try {
          const original = await write(file, pending, signal, progress, (window) => hasher.update(window));
          const address = hex(hasher.digest());
          const files: (readonly [string, typeof original])[] = [[ORIGINAL, original]];
          if (preview !== undefined) files.push([PREVIEW, await write(new Blob([preview as Uint8Array<ArrayBuffer>]), pending, signal, () => undefined, () => undefined)]);
          for (const [prefix, { reference, written }] of files) {
            const missing = await store().hold(`${prefix}${address}:${byteFileUrl(reference)!}`, written, { signal });
            if (missing.length > 0) throw new Error("document-original.incomplete");
            if (documentId !== undefined) await store().hold(`${NAMED}${address}:${documentId}`, written, { signal });
          }
          return address;
        } finally {
          await store().acknowledge(pending).catch(() => undefined);
        }
      },
    }),
    portFor: (documentId) => ({
      isCurrent: () => true,
      async open(selector, signal) {
        signal.throwIfAborted();
        const address = selector.hash.replace(/^blake3:/, "");
        const names = await store().holders();
        const file = (selector.side !== undefined && selector.side <= DOCUMENT_PREVIEW_SIDE ? filed(names, PREVIEW, address) : null) ?? filed(names, ORIGINAL, address);
        if (file === null) throw new Error(DOCUMENT_ORIGINAL_MISSING);
        if (documentId !== undefined) await name(documentId, address).catch((error: unknown) => console.warn("[os-shell] a shown original was not named", error));
        const chunks = await chunksOf(file);
        signal.throwIfAborted();
        return request(selector.hash, file, chunks);
      },
    }),
    async collect(signal) {
      const alive = new Set([...(await owners.saved()), ...(await owners.open())]);
      const names = await store().holders();
      const named = new Map<string, string[]>();
      for (const holder of names) {
        if (!holder.startsWith(NAMED)) continue;
        const address = holder.slice(NAMED.length, NAMED.length + 64);
        named.set(address, [...(named.get(address) ?? []), holder.slice(NAMED.length + 65)]);
      }
      const live = new Set<string>();
      for (const holder of names) {
        const prefix = [ORIGINAL, PREVIEW].find((candidate) => holder.startsWith(candidate));
        if (prefix === undefined) continue;
        const address = holder.slice(prefix.length, prefix.length + 64);
        const file = parseByteFileUrl(holder.slice(prefix.length + 65));
        const documents = named.get(address);
        if (file === null || (documents !== undefined && !documents.some((documentId) => alive.has(documentId)))) continue;
        for (const blob of await blobsOf(file).catch(() => [])) live.add(blob);
      }
      const { deletedBytes } = await store().collect(live, { collectable: (holder) => [ORIGINAL, PREVIEW, NAMED].some((prefix) => holder.startsWith(prefix)), graceMs: DOCUMENT_ORIGINAL_GRACE_MS, ...(signal ? { signal } : {}) });
      return { deleted: deletedBytes };
    },
  };
}

let shared: DocumentOriginals | undefined;
const COLLECT_AFTER_MS = 30_000;
/** 🏝️ Whether the browser data folder is where this page's documents are saved, so it can tell which of them are left. */
const savesInBrowser = (): boolean => {
  const env = (import.meta as unknown as { readonly env?: Readonly<Record<string, string | undefined>> }).env;
  return !env?.VITE_S_HUB_URL && (!env?.VITE_S_DATA_DIR || isBrowserFolderPathV1(env.VITE_S_DATA_DIR));
};
/** 🏠️ The originals of the documents only this browser holds, one for every program and window of the page. A page whose
 * documents are saved in the browser collects once, after they had time to open. */
export const localDocumentOriginals = (): DocumentOriginals => {
  if (shared) return shared;
  shared = browserDocumentOriginals();
  const originals = shared;
  if (savesInBrowser()) setTimeout(() => void originals.collect().catch((error: unknown) => console.warn("[os-shell] originals were not collected", error)), COLLECT_AFTER_MS);
  return originals;
};
