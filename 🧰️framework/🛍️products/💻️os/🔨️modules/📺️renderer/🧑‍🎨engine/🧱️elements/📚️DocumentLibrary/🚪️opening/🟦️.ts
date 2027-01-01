import type { BrowserEntryV1, BrowserStoreV1, BrowserWriteV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import type { BrowserBlobsV1, BrowserLibraryV1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import type { BrowserBlobStore } from "../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

/** 🫧️ The pinned blob store as the library's port: the file format names an encoding as text, which the store verifies before it keeps the blob. */
export const browserLibraryBlobsV1 = (cache: BrowserBlobStore): BrowserBlobsV1 => ({
  get: cache.get,
  hold: cache.hold,
  acknowledge: cache.acknowledge,
  pin: (holder, blobs, options) => cache.pin(holder, blobs as Parameters<BrowserBlobStore["pin"]>[1], options),
});

/** 📇️ The documents this page's programs created and kept in the browser, by the identity their maker answers with: the
 * maker then asks the shell to open exactly that one, which no list of files on a disk knows. */
export function createCreatedDocumentsV1(): Readonly<{ keep(documentId: string, key: string): void; open(documentId: string, open: (key: string) => Promise<boolean>): Promise<boolean> }> {
  const keys = new Map<string, string>();
  return Object.freeze({
    keep(documentId: string, key: string) { keys.set(documentId, key); },
    open: async (documentId: string, open: (key: string) => Promise<boolean>) => {
      const key = keys.get(documentId);
      return key === undefined ? false : open(key);
    },
  });
}

/** 🧩️ One fresh program instance the shell started for a stored document, not yet shown. */
export type BrowserDocumentProgramV1 = Readonly<{
  load(archive: Uint8Array, signal: AbortSignal, revision: number): Promise<void>;
  initializeNew?(): Promise<void>;
  archive(): Promise<Uint8Array>;
  identity(): Promise<string | null>;
  attach(documentId: string, key: string): Promise<boolean>;
  publish(name: string): Promise<boolean>;
  discard(): Promise<void>;
}>;
export type BrowserDocumentOpeningPortV1 = Readonly<{
  store: Pick<BrowserStoreV1, "read">;
  writeInitial(id: string, archive: Uint8Array, schema: string): Promise<BrowserWriteV1>;
  start(schema: string): Promise<BrowserDocumentProgramV1 | null>;
  /** 🩹️ Called when the drawing shown is an earlier save, the last one being unreadable. */
  recovered?(): void;
}>;

/** 🪝️ Waits for an opening phase until it is cancelled and retires a late result that holds resources. */
export async function awaitBrowserOpeningPhaseV1<T>(signal: AbortSignal, start: () => Promise<T>, retire?: (value: T) => Promise<void>): Promise<T> {
  signal.throwIfAborted();
  const cancelled = Promise.withResolvers<never>();
  const abort = () => cancelled.reject(signal.reason);
  signal.addEventListener("abort", abort, { once: true });
  let adopted = false;
  const task = Promise.resolve().then(() => { signal.throwIfAborted(); return start(); });
  try {
    const value = await Promise.race([task, cancelled.promise]);
    signal.throwIfAborted();
    adopted = true;
    return value;
  } finally {
    signal.removeEventListener("abort", abort);
    if (!adopted && retire) void task.then(retire).catch(() => {});
  }
}

/** 🚪️ Opens one stored document through the shell's own path: a fresh program, the stored archive, the browser binding, then publication. Anything refused or cancelled discards the program. A new blank document is initialized before its first archive is kept. */
export async function openBrowserDocumentV1(port: BrowserDocumentOpeningPortV1, entry: Pick<BrowserEntryV1, "id" | "name" | "schema">, signal: AbortSignal, options: Readonly<{ birth?: "blank"; expectedDocumentId?: string }> = {}): Promise<void> {
  const program = await awaitBrowserOpeningPhaseV1(signal, () => port.start(entry.schema), async value => { await value?.discard(); });
  if (program === null) throw new Error("browser-document.program-unavailable");
  try {
    signal.throwIfAborted();
    const stored = await awaitBrowserOpeningPhaseV1(signal, () => port.store.read(entry.id));
    signal.throwIfAborted();
    if (options.expectedDocumentId !== undefined && (stored === null || stored.recovered)) throw new Error("browser-document.stored-source-unavailable");
    if (stored !== null) await awaitBrowserOpeningPhaseV1(signal, () => program.load(stored.bytes, signal, stored.revision));
    else {
      if (options.birth === "blank" && program.initializeNew) await awaitBrowserOpeningPhaseV1(signal, program.initializeNew);
      const archive = await awaitBrowserOpeningPhaseV1(signal, () => program.archive());
      signal.throwIfAborted();
      const written = await port.writeInitial(entry.id, archive, entry.schema);
      if (!written.ok) throw Object.assign(new Error("browser-document.not-stored"), { name: written.reason === "quota" ? "QuotaExceededError" : "Error" });
    }
    signal.throwIfAborted();
    const documentId = await awaitBrowserOpeningPhaseV1(signal, () => program.identity());
    signal.throwIfAborted();
    if (documentId === null) throw new Error("browser-document.identity-unavailable");
    if (options.expectedDocumentId !== undefined && documentId !== options.expectedDocumentId) throw new Error("browser-document.identity-mismatch");
    if (!(await program.attach(documentId, entry.id))) throw new Error("browser-document.attachment-refused");
    signal.throwIfAborted();
    if (!(await program.publish(entry.name))) throw new Error("browser-document.not-shown");
    if (stored?.recovered) port.recovered?.();
  } catch (error) {
    await program.discard();
    throw error;
  }
}

/** 🆕️ Lists a new untitled document and opens it; one that cannot be opened leaves no entry behind. Answers its library id. */
export async function createBrowserDocumentV1(port: BrowserDocumentOpeningPortV1, library: Pick<BrowserLibraryV1, "create" | "remove" | "purge">, schema: string, signal: AbortSignal, origin?: string): Promise<string> {
  const id = await library.create("", schema, origin);
  try {
    await openBrowserDocumentV1(port, { id, name: "", schema }, signal, { birth: "blank" });
  } catch (error) {
    await library.remove(id);
    await library.purge(id);
    throw error;
  }
  return id;
}
