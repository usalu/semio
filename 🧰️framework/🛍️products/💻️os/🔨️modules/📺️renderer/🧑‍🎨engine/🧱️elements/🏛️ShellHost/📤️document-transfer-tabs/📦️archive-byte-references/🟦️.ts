import type { AppDefinition } from "@semio-tech/framework";
import type { DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { decodeArchiveByteFileReferencesV1 } from "../🫧️byte-files/🟦️.ts";

type Control = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;

/** 🧾️ Detects the app declaration for external byte files. */
export function archiveDeclaresByteFilesV1(_handle: PluginWasmHandle, app: AppDefinition): boolean {
  return (app.commands ?? []).some(command => (command.args ?? []).some(arg => arg.id === "fileReferenceAbove"));
}

/** 🔎️ Reads byte-file references from an already admitted exact archive instance. */
export async function readArchiveByteReferencesV1(handle: PluginWasmHandle, instance: number, archive: DocumentArchivePack, signal: AbortSignal) {
  signal.throwIfAborted();
  if (archive.members.length) throw new Error("archive-byte-files.members-unavailable");
  const value = await handle.readDecodedState(instance, { part: "archive-byte-references-v1" });
  signal.throwIfAborted();
  return decodeArchiveByteFileReferencesV1(value);
}

/** 🪪️ Inspects the captured archive in a disposable instance of its owning app. */
export async function inspectArchiveByteReferencesV1(handle: PluginWasmHandle, app: AppDefinition, archive: DocumentArchivePack, control: Control) {
  control.signal.throwIfAborted();
  if (!archiveDeclaresByteFilesV1(handle, app)) return [];
  if (archive.members.length) throw new Error("archive-byte-files.members-unavailable");
  if (!handle.loadAppDocumentArchive) throw new Error("archive-byte-files.load-unavailable");
  const instance = await handle.createApp(app.id);
  try { control.signal.throwIfAborted(); await handle.loadAppDocumentArchive(instance, archive, control.signal, status => control.progress?.(status.completed, status.total > 0 ? status.total : null)); return await readArchiveByteReferencesV1(handle, instance, archive, control.signal); }
  finally { await handle.destroyApp(instance); }
}
