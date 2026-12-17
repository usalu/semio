import os
from pathlib import Path

framework = Path("🧰️framework/🔨️modules/🧾️app-channel")
os_modules = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
elements = os_modules / "📺️renderer/🧑‍🎨engine/🧱️elements"
runtime = elements / "🔌️PluginRuntime"
portable = os_modules / "📡️spr/🧵️channel/📦️archive/📦️portable/🟦️.ts"
channel = framework / "🟦️.ts"
archive = framework / "🧳️archive-transfer/🟦️.ts"
contract = runtime / "🧷️handle-contract/🟦️.ts"
adapter = runtime / "🔗️channel-adapter/🟦️.ts"
shell = elements / "🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
changes = {}

def edit(path, old, updated):
    original = path.read_text()
    before = changes.get(path, (original, original))[1]
    if before.count(old) != 1:
        raise ValueError(f"{path}: anchor count is {before.count(old)} for {old[:80]}")
    changes[path] = (original, before.replace(old, updated, 1))

def imports(path, anchor, symbols, target):
    relative = os.path.relpath(target, path.parent).replace(os.sep, "/")
    edit(path, anchor, f'import {{ {symbols} }} from "{relative}";\n{anchor}')

edit(portable, "const HEADER_BYTES = 24;\n", """const HEADER_BYTES = 24;
export const PORTABLE_ARCHIVE_MAGIC_BYTES = MAGIC.length;
/** 🧭️ Recognizes the portable archive before the whole canonical archive is decoded. */
export function isPortableArchiveHeader(prefix: Uint8Array): boolean {
  return prefix.length >= MAGIC.length && MAGIC.every((byte, position) => byte === prefix[position]);
}
""")
edit(portable, "if (!MAGIC.every((byte, position) => byte === header[position]))", "if (!isPortableArchiveHeader(header))")
edit(archive, '''    progress?: (status: DocumentArchiveLoadStatus) => void,
  ): Promise<void> {
    const root = { pack: Uint8Array.from(archive.parent_pack), spr: Uint8Array.from(archive.parent_spr) };
    await this.drive("loadDocumentArchive", new DocumentArchiveLoadHost(archive), [], signal, progress);''', '''    progress?: (status: DocumentArchiveLoadStatus) => void,
    bindOperation?: (operation: number) => void,
  ): Promise<void> {
    const root = { pack: Uint8Array.from(archive.parent_pack), spr: Uint8Array.from(archive.parent_spr) };
    await this.drive("loadDocumentArchive", new DocumentArchiveLoadHost(archive), [], signal, progress, bindOperation);''')
edit(archive, '''    progress?: (status: DocumentArchiveLoadStatus) => void,
  ): Promise<{ readonly completed: number } | { readonly code: string }> {''', '''    progress?: (status: DocumentArchiveLoadStatus) => void,
    bindOperation?: (operation: number) => void,
  ): Promise<{ readonly completed: number } | { readonly code: string }> {''')
edit(archive, '      const replyFrames = await this.ledger.send(step.command);', '''      if ("LoadDocumentArchive" in step.command) bindOperation?.(step.command.LoadDocumentArchive.seq);
      const replyFrames = await this.ledger.send(step.command);''')
edit(channel, '''  loadDocumentArchive(archive: DocumentArchivePack, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void): Promise<void> {
    return this.archives.load(archive, signal, progress);
  }''', '''  loadDocumentArchive(archive: DocumentArchivePack, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void,
    bindOperation?: (operation: number) => void): Promise<void> {
    return this.archives.load(archive, signal, progress, bindOperation);
  }''')
imports(contract, 'import type { PluginOperationDiagnostic }', 'type OpenPortableArchive', portable)
edit(contract, '''  readonly loadAppDocumentArchive?: (instanceId: number, archive: DocumentArchivePack, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void) => Promise<void>;''', '''  readonly loadAppDocumentArchive?: (instanceId: number, archive: DocumentArchivePack, signal?: AbortSignal,
    progress?: (status: DocumentArchiveLoadStatus) => void, portable?: OpenPortableArchive) => Promise<void>;''')
edit(adapter, 'import { OperationDiagnosticObservers }', '''import { openBlobPagePlanOwner } from "../🛰️runtime-singletons/blob-page-effect.ts";
import { OperationDiagnosticObservers }''')
imports(adapter, 'import { OperationDiagnosticObservers }', 'browserBlobPageStore', os_modules / "🏪️store/📦️blob/📄️pages/http.ts")
edit(adapter, '    loadAppDocumentArchive: (instanceId, archive, signal, progress) => requireChannel(instanceId).loadDocumentArchive(archive, signal, progress),', '''    loadAppDocumentArchive: async (instanceId, archive, signal, progress, portable) => {
      const channel = requireChannel(instanceId);
      if (!requireActorId) {
        if (portable) throw new Error("archive.blob-plan.owner");
        return channel.loadDocumentArchive(archive, signal, progress);
      }
      const actorId = requireActorId(instanceId);
      const current = () => {
        if (disposing || channels.get(instanceId) !== channel) return false;
        try { return requireActorId(instanceId) === actorId; } catch { return false; }
      };
      const owner = openBlobPagePlanOwner(actorId, current, async (roots, signal) => {
        if (portable) await portable.restoreAuthorizedClosure(roots, browserBlobPageStore(globalThis.location.origin), signal);
      }, undefined, signal);
      try {
        await channel.loadDocumentArchive(archive, signal, progress, owner.bindOperation);
        if (portable && !owner.complete()) throw new Error("archive.blob-plan.incomplete");
      } finally {
        owner.release();
      }
    },''')
imports(shell, 'import { programRetirementKeepsDocumentV1', 'isPortableArchiveHeader, openPortableArchive, PORTABLE_ARCHIVE_MAGIC_BYTES, type OpenPortableArchive', portable)
edit(shell, '''      let archive: DocumentArchivePack;
      try {
        const bytes = await readBlobBytesBoundedV1(picked, {
          signal: task.signal, maximumBytes: DOCUMENT_ARCHIVE_MAXIMUM_BYTES, chunkBytes: NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1, progress: task.progress,
        });
        task.signal.throwIfAborted();
        archive = decodeDocumentArchiveBytes(bytes);''', '''      let archive: DocumentArchivePack;
      let portable: OpenPortableArchive | undefined;
      try {
        const prefix = await readPickedFileHeadV1(picked, PORTABLE_ARCHIVE_MAGIC_BYTES, task.signal);
        let bytes: Uint8Array;
        if (isPortableArchiveHeader(prefix)) {
          portable = await openPortableArchive({
            size: picked.size, current,
            read: (offset, length, signal) => readPickedFileRangeV1(picked, offset, offset + length, signal),
          }, task.signal);
          bytes = new Uint8Array(portable.canonical.size);
          for (let offset = 0; offset < bytes.length; offset += NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1) {
            const chunk = await portable.canonical.read(offset, Math.min(NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1, bytes.length - offset), task.signal);
            bytes.set(chunk, offset);
            task.progress(offset + chunk.length, bytes.length);
          }
        } else {
          bytes = await readBlobBytesBoundedV1(picked, {
            signal: task.signal, maximumBytes: DOCUMENT_ARCHIVE_MAXIMUM_BYTES, chunkBytes: NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1, progress: task.progress,
          });
        }
        task.signal.throwIfAborted();
        archive = decodeDocumentArchiveBytes(bytes);''')
edit(shell, '''      await load(archiveInstanceId, archive, task.signal, (status) => task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId, operation: status.operation, state: status.state }));''', '''      const progress = (status: import("@semio-tech/framework/wire-contracts").DocumentArchiveLoadStatus) =>
        task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId, operation: status.operation, state: status.state });
      if (portable) await load(archiveInstanceId, archive, task.signal, progress, portable);
      else await load(archiveInstanceId, archive, task.signal, progress);''')
for path, (old, new) in changes.items():
    if path.read_text() != old:
        raise ValueError(f"Shared source changed before write: {path}")
    path.write_text(new)
    print(path)
