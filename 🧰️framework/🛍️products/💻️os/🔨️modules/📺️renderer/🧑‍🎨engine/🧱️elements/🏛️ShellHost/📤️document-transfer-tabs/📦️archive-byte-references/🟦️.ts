import type { AppDefinition } from "@semio-tech/framework";
import type { DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { decodeArchiveByteFileReferencesV1 } from "../🫧️byte-files/🟦️.ts";

type Control = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;
type ArchiveApp = Pick<AppDefinition, "id" | "commands">;
type ArchiveHandle = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readDecodedState">;

/** 🧾️ Detects the app declaration for external byte files. */
export function archiveDeclaresByteFilesV1(app: ArchiveApp): boolean {
  return (app.commands ?? []).some(command => (command.args ?? []).some(arg => arg.id === "fileReferenceAbove"));
}

/** 🔎️ Reads byte-file references from an already admitted exact archive instance. */
export async function readArchiveByteReferencesV1(handle: ArchiveHandle, instance: number, archive: DocumentArchivePack, signal: AbortSignal) {
  signal.throwIfAborted();
  if (archive.members.length) throw new Error("archive-byte-files.members-unavailable");
  const value = await handle.readDecodedState(instance, { part: "archive-byte-references-v1" });
  signal.throwIfAborted();
  return decodeArchiveByteFileReferencesV1(value);
}

/** 🪪️ The app's reader refused a disposable read-back of a proposed portable archive. */
export class PortableArchiveReadbackErrorV1 extends Error {
  constructor(cause: unknown) {
    super("document-archive.read-back-failed", { cause });
  }
}

async function inspectArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control, byteFiles: boolean) {
  control.signal.throwIfAborted();
  if (byteFiles && archive.members.length) throw new Error("archive-byte-files.members-unavailable");
  if (!handle.loadAppDocumentArchive) throw new PortableArchiveReadbackErrorV1("archive reader unavailable");
  const instance = await handle.createApp(app.id);
  try {
    control.signal.throwIfAborted();
    try {
      await handle.loadAppDocumentArchive(instance, archive, control.signal, status => control.progress?.(status.completed, status.total > 0 ? status.total : null));
    } catch (cause) {
      control.signal.throwIfAborted();
      throw new PortableArchiveReadbackErrorV1(cause);
    }
    control.signal.throwIfAborted();
    return byteFiles ? await readArchiveByteReferencesV1(handle, instance, archive, control.signal) : [];
  } finally {
    await handle.destroyApp(instance);
  }
}

/** 🧺️ Resolves byte-file references when a kept archive is already being backed up. */
export async function inspectArchiveByteReferencesV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  control.signal.throwIfAborted();
  return archiveDeclaresByteFilesV1(app) ? inspectArchiveV1(handle, app, archive, control, true) : [];
}

/** 📤️ Confirms that the exact exported archive can reopen and gathers its file references in the same disposable app. */
export function inspectPortableArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  return inspectArchiveV1(handle, app, archive, control, archiveDeclaresByteFilesV1(app));
}
