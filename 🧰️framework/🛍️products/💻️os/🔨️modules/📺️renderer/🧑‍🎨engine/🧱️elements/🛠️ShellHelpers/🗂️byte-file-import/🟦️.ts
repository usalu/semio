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

const declaredCommands = (app: AppDefinition | undefined) => {
  const declared = app as ByteFileApp | undefined;
  return [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap(mode => mode.commands ?? [])];
};
const declaredByteFileMaximum = (command: DeclaredCommand | undefined) => {
  const schema = command?.args?.find(arg => arg.id === BYTE_FILE_ABOVE_ARG)?.schema as { max?: number } | undefined;
  return typeof schema?.max === "number" ? schema.max : undefined;
};

/** 🔎️ The size above which `action` takes a file by reference; `undefined` when it always takes its text. */
export function byteFileAboveV1(app: AppDefinition | undefined, action: string): number | undefined {
  return declaredByteFileMaximum(declaredCommands(app).find(entry => entry.id === action));
}

/** 🧾️ Whether a manifest advertises that its documents may contain browser byte-file references. */
export function appDeclaresByteFilesV1(app: AppDefinition): boolean {
  return declaredCommands(app).some(command => declaredByteFileMaximum(command) !== undefined);
}

let device: BrowserBlobStore | undefined;

/** 📌️ Pins the bytes of `file` under a holder of its own and answers its `semio-blob:` URL. A cancelled or failed write
 * releases what it had pinned. */
export async function keepByteFileV1(
  file: Blob,
  control: Readonly<{ signal: AbortSignal; progress: (written: number, total: number) => void }>,
  store: Pick<BrowserBlobStore, "pin" | "acknowledge"> = (device ??= browserBlobStore({ factory: globalThis.indexedDB })),
): Promise<string> {
  const holder = `byte-file:${crypto.randomUUID()}`;
  try {
    const written = await writeByteFile(
      file.size,
      async (from, to) => new Uint8Array(await file.slice(from, to).arrayBuffer()),
      (blobs) => store.pin(holder, blobs.map((blob) => ({ ...blob, mediaType: "application/octet-stream" })), { signal: control.signal }),
      control,
    );
    control.signal.throwIfAborted();
    return byteFileUrl(written)!;
  } catch (error) {
    await store.acknowledge(holder).catch(() => undefined);
    throw error;
  }
}
