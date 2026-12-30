/** 🗂️ A picked file too large to travel as text stays in this browser: it is written as a byte file into the blob store, and
 * the import command receives the URL that names it. A command asks for this with a hidden argument whose maximum is the
 * largest file it still takes as a data URL.
 * @see ../../🌐️World3dHost/🫙️byte-file-source/🟦️.ts */
import type { AppDefinition } from "@semio-tech/framework";
import { byteFileUrl, writeByteFile } from "../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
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
export type SubmittedByteFileV1 = Readonly<{ url: string; hashes: ReadonlySet<string>; release(): Promise<void> }>;

const submittedByDocument = new WeakMap<object, Set<SubmittedByteFileV1>>();
const retiring = new WeakSet<SubmittedByteFileV1>();

/** 🧷️ Associates a submitted pick with the exact attached document lifetime. */
export function trackSubmittedByteFileV1(owner: object, file: SubmittedByteFileV1): () => void {
  let files = submittedByDocument.get(owner);
  if (files === undefined) submittedByDocument.set(owner, files = new Set());
  const pending = files;
  pending.add(file);
  return () => { pending.delete(file); };
}

/** 💾️ Releases a temporary holder only after the same document’s durable reference index covers its whole tree. */
export async function retireSavedByteFilesV1(owner: object, read: () => Promise<readonly string[]>, current: () => boolean): Promise<void> {
  const pending = submittedByDocument.get(owner);
  if (pending === undefined || pending.size === 0 || !current()) return;
  const durable = new Set(await read());
  for (const file of pending) {
    if (!current()) return;
    if (retiring.has(file) || ![...file.hashes].every(hash => durable.has(hash))) continue;
    retiring.add(file);
    try {
      await file.release();
      pending.delete(file);
    } finally {
      retiring.delete(file);
    }
  }
}

/** 📌️ Pins an exact file under a temporary holder and returns its URL and custody release. */
async function stageByteFileV1(file: Blob, control: ByteFileControl, store: ByteFileStore) {
  const holder = `byte-file:${crypto.randomUUID()}`;
  const hashes = new Set<string>();
  const release = async () => {
    const { retained } = await store.acknowledge(holder);
    if (retained) throw new Error("byte-file.holder-retirement-incomplete");
  };
  try {
    const written = await writeByteFile(
      file.size,
      async (from, to) => new Uint8Array(await file.slice(from, to).arrayBuffer()),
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
  const submitted = new Set<string>();
  const submitMany = (references: readonly string[]): SubmittedByteFileV1[] => {
    const files = [...new Set(references)].flatMap(url => {
      if (submitted.has(url)) return [];
      const file = pending.get(url);
      if (file === undefined) throw new Error("byte-file.unowned-picker-reference");
      return [file];
    });
    for (const { url } of files) {
      pending.delete(url);
      submitted.add(url);
    }
    return files;
  };
  return {
    submitMany,
    async keep(file: Blob, control: ByteFileControl): Promise<string> {
      const staged = await stageByteFileV1(file, control, store ?? (device ??= browserBlobStore({ factory: globalThis.indexedDB })));
      if (pending.has(staged.url) || submitted.has(staged.url)) await staged.release();
      else pending.set(staged.url, staged);
      return staged.url;
    },
    submit(payload: unknown): SubmittedByteFileV1 | undefined {
      if (typeof payload !== "string" || !payload.startsWith("semio-blob:")) return undefined;
      return submitMany([payload])[0];
    },
    async release(): Promise<void> {
      const unsubmitted = [...pending.values()];
      pending.clear();
      submitted.clear();
      await Promise.all(unsubmitted.map(file => file.release()));
    },
  };
}
