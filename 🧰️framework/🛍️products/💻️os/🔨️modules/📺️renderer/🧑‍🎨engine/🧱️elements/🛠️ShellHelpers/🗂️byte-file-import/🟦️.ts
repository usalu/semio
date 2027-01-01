/** 🗂️ A picked file too large to travel as text stays in this browser: it is written as a byte file into the blob store, and
 * the import command receives the URL that names it. A command asks for this with a hidden argument whose maximum is the
 * largest file it still takes as a data URL.
 * @see ../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts */
import type { AppDefinition } from "@semio-tech/framework";
import { Blake3Hasher } from "@semio-tech/framework-hash";
import { BYTE_CHUNK_BYTES, byteFileUrl, writeByteFile } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { browserBlobStore, type BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

export const BYTE_FILE_ABOVE_ARG = "fileReferenceAbove";

type DeclaredCommand = Readonly<{ id: string; args?: readonly Readonly<{ id: string; schema: unknown }>[] }>;
type ByteFileApp = Readonly<{ commands?: readonly DeclaredCommand[]; modes?: readonly Readonly<{ commands?: readonly DeclaredCommand[] }>[] }>;

const declaredCommands = (app: ByteFileApp | undefined) =>
  [...(app?.commands ?? []), ...(app?.modes ?? []).flatMap(mode => mode.commands ?? [])];
const declaredByteFileMaximum = (command: DeclaredCommand | undefined) => {
  const schema = command?.args?.find(arg => arg.id === BYTE_FILE_ABOVE_ARG)?.schema as { max?: number } | undefined;
  return typeof schema?.max === "number" ? schema.max : undefined;
};

const declaredFileCatalog = (command: DeclaredCommand | undefined) => {
  const marker = command?.args?.find(arg => arg.id === "fileCatalog")?.schema as { kind?: string; options?: readonly { value: string }[] } | undefined;
  const assets = command?.args?.find(arg => arg.id === "fileCatalogAssets")?.schema as { kind?: string } | undefined;
  const schema = marker?.options?.[0]?.value;
  return marker?.kind === "string" && marker.options?.length === 1 && assets?.kind === "string" &&
    typeof schema === "string" && schema.length > 0 && schema.length <= 100 ? schema : undefined;
};

/** 🎒️ Returns the manifest schema exclusively negotiated by this portable catalog picker action. */
export function fileCatalogSchemaV1(app: AppDefinition | undefined, action: string): string | undefined {
  return declaredFileCatalog(declaredCommands(app).find(entry => entry.id === action));
}

/** 🔎️ The size above which `action` takes a file by reference; `undefined` when it always takes its text. */
export function byteFileAboveV1(app: AppDefinition | undefined, action: string): number | undefined {
  return declaredByteFileMaximum(declaredCommands(app).find(entry => entry.id === action));
}

/** 🧾️ Whether a manifest advertises that its documents may contain browser byte-file references. */
export function appDeclaresByteFilesV1(app: ByteFileApp): boolean {
  return declaredCommands(app).some(command => declaredByteFileMaximum(command) !== undefined || declaredFileCatalog(command) !== undefined);
}

let device: BrowserBlobStore | undefined;

type ByteFileControl = Readonly<{ signal: AbortSignal; progress: (written: number, total: number) => void }>;
type ByteFileStore = Pick<BrowserBlobStore, "pin" | "acknowledge">;
export type ByteFileContentClaimV1 = Readonly<{ byteSize: number; contentBlake3: string }>;
export type SubmittedByteFileV1 = Readonly<{ url: string; hashes: ReadonlySet<string>; release(): Promise<void> }>;

const submittedByDocument = new WeakMap<object, Map<SubmittedByteFileV1, () => boolean>>();
const retiring = new WeakSet<SubmittedByteFileV1>();

/** 🧷️ Associates a submitted pick with the exact attached document lifetime. */
export function trackSubmittedByteFileV1(owner: object, file: SubmittedByteFileV1, ready: () => boolean = () => true): () => void {
  let files = submittedByDocument.get(owner);
  if (files === undefined) submittedByDocument.set(owner, files = new Map());
  const pending = files;
  pending.set(file, ready);
  return () => { pending.delete(file); };
}

/** 💾️ Releases a temporary holder only after the same document’s durable reference index covers its whole tree. */
export async function retireSavedByteFilesV1(owner: object, read: () => Promise<readonly string[]>, current: () => boolean,
  prove?: (hashes: readonly string[], release: () => Promise<boolean>) => Promise<boolean>): Promise<void> {
  const pending = submittedByDocument.get(owner);
  if (pending === undefined || pending.size === 0 || !current() || prove === undefined) return;
  const eligible = [...pending].filter(([, ready]) => ready());
  if (eligible.length === 0) return;
  const durable = new Set(await read());
  for (const [file, ready] of eligible) {
    if (!current()) return;
    if (pending.get(file) !== ready || !ready() || retiring.has(file) || ![...file.hashes].every(hash => durable.has(hash))) continue;
    retiring.add(file);
    try {
      const released = await prove([...file.hashes], async () => {
        if (!current() || pending.get(file) !== ready || !ready()) return false;
        await file.release();
        return true;
      });
      if (released) pending.delete(file);
    } finally {
      retiring.delete(file);
    }
  }
}

/** 📌️ Pins an exact file under a temporary holder and returns its URL and custody release. */
async function stageByteFileV1(file: Blob, control: ByteFileControl, store: ByteFileStore, cleanup: Set<() => Promise<void>>, claim?: ByteFileContentClaimV1) {
  const claimedDigest = claim?.contentBlake3;
  if (claim !== undefined && (file.size !== claim.byteSize || typeof claimedDigest !== "string" || !/^[0-9a-f]{64}$/.test(claimedDigest))) throw new Error("byte-file.content-claim");
  const contentHash = claimedDigest === undefined ? undefined : new Blake3Hasher();
  const holder = `byte-file:${crypto.randomUUID()}`;
  const hashes = new Set<string>();
  const release = async () => {
    const { retained } = await store.acknowledge(holder);
    if (retained) throw new Error("byte-file.holder-retirement-incomplete");
    cleanup.delete(release);
  };
  cleanup.add(release);
  try {
    const written = await writeByteFile(
      file.size,
      async (from, to) => {
        const bytes = new Uint8Array(await file.slice(from, to).arrayBuffer());
        control.signal.throwIfAborted();
        if (contentHash) {
          let since = performance.now();
          for (let at = 0; at < bytes.length; at += BYTE_CHUNK_BYTES) {
            contentHash.update(bytes.subarray(at, at + BYTE_CHUNK_BYTES));
            if (performance.now() - since >= 8) {
              await new Promise<void>(resolve => setTimeout(resolve, 0));
              control.signal.throwIfAborted();
              since = performance.now();
            }
          }
          if (to === file.size) {
            const digest = Array.from(contentHash.digest(), byte => byte.toString(16).padStart(2, "0")).join("");
            if (digest !== claimedDigest) throw new Error("byte-file.content-claim");
          }
        }
        return bytes;
      },
      async (blobs) => {
        await store.pin(holder, blobs.map(blob => ({ ...blob, mediaType: "application/octet-stream" })), { signal: control.signal });
        for (const blob of blobs) hashes.add(blob.hash);
      },
      control,
    );
    control.signal.throwIfAborted();
    return { url: byteFileUrl(written)!, hashes, release };
  } catch (error) {
    await release().catch(() => undefined);
    throw error;
  }
}

/** 🧳 Keeps a pick's byte files recoverable until their exact URL reaches a guest invocation. */
export function createByteFileStagingV1(store?: ByteFileStore) {
  const pending = new Map<string, SubmittedByteFileV1>();
  const cleanup = new Set<() => Promise<void>>();
  const submitted = new Set<string>();
  const lifetime = new AbortController();
  const writing = new Set<Promise<string>>();
  let closing: Promise<void> | undefined;
  const submitMany = (references: readonly string[]): SubmittedByteFileV1[] => {
    const files = [...new Set(references)].flatMap(url => {
      if (submitted.has(url)) return [];
      const file = pending.get(url);
      if (file === undefined) throw new Error("byte-file.unowned-picker-reference");
      return [file];
    });
    for (const { url, release } of files) {
      pending.delete(url);
      cleanup.delete(release);
      submitted.add(url);
    }
    return files;
  };
  const keep = (file: Blob, control: ByteFileControl, claim?: ByteFileContentClaimV1): Promise<string> => {
    const signal = AbortSignal.any([control.signal, lifetime.signal]);
    const task = (async () => {
      signal.throwIfAborted();
      const staged = await stageByteFileV1(file, { ...control, signal }, store ?? (device ??= browserBlobStore({ factory: globalThis.indexedDB })), cleanup, claim);
      if (signal.aborted || pending.has(staged.url) || submitted.has(staged.url)) await staged.release();
      else pending.set(staged.url, staged);
      signal.throwIfAborted();
      if (submitted.has(staged.url)) throw new Error("byte-file.already-submitted");
      return staged.url;
    })();
    writing.add(task);
    const forget = () => { writing.delete(task); };
    void task.then(forget, forget);
    return task;
  };
  return {
    submitMany,
    keep: (file: Blob, control: ByteFileControl) => keep(file, control),
    /** 🧾️ Compares the flat source digest while writing the same bytes to the separately addressed tree. */
    keepVerified: (file: Blob, claim: ByteFileContentClaimV1, control: ByteFileControl) => keep(file, control, claim),
    submit(payload: unknown): SubmittedByteFileV1 | undefined {
      if (typeof payload !== "string" || !payload.startsWith("semio-blob:")) return undefined;
      return submitMany([payload])[0];
    },
    release(): Promise<void> {
      if (closing) return closing;
      const closed = Promise.withResolvers<void>();
      closing = closed.promise;
      pending.clear();
      submitted.clear();
      lifetime.abort();
      void Promise.allSettled([...writing]).then(async () => {
        const results = await Promise.allSettled([...cleanup].map(release => release()));
        const failed = results.find(result => result.status === "rejected");
        if (failed) {
          closing = undefined;
          closed.reject(failed.reason);
        } else closed.resolve();
      });
      return closing;
    },
  };
}
