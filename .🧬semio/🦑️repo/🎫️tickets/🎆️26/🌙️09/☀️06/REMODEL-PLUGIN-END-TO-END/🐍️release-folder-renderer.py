"""📂 Replays the audited renderer folder path on the pinned browser build."""

import re
import sys
from pathlib import Path


live, checkout = map(Path, sys.argv[1:])
actor = Path("🧰️framework/🔨️modules/🎭️actor")
elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
runtime = elements / "🔌️PluginRuntime"
host = elements / "🏛️ShellHost"
outputs = {}


def read(path, workspace=live):
    return (workspace / path).read_text(encoding="utf-8")


def edit(path, patch):
    destination = checkout / path
    before = outputs.get(destination, read(path, checkout))
    outputs[destination] = patch(before)


def replace(before, after):
    def apply(content):
        if after in content:
            return content
        if content.count(before) != 1:
            raise ValueError(f"Pinned source changed at {before[:120]}")
        return content.replace(before, after)
    return apply


def synced_block(path, start, end):
    pattern = re.compile(re.escape(start) + r".*?(?=" + re.escape(end) + ")", re.S)
    updated = pattern.search(read(path)).group()
    edit(path, lambda content: replace(pattern.search(content).group(), updated)(content))


def live_lines(path, pattern):
    return re.search(pattern, read(path), re.M).group()


turn = actor / "🖼️wire-turn/🔖️turn-result/🟦️.ts"
guard_import = live_lines(turn, r"^import \{ isFolderArchiveLoadReplyBytes \}.*$\n")
edit(turn, replace("// #endregion 🔌️Imports\n", guard_import + "// #endregion 🔌️Imports\n"))
synced_block(turn, "export function shellFrameBytes(", "/** 🕹️ Every `Invocation` frame")
edit(turn, replace("    if (bytesStartWith(payload, TYPED_OPERATION_PAGE_MAGIC) || bytesStartWith(payload, TYPED_OPERATION_ACK_MAGIC)) continue;",
                   '    if (shellPayloadKind(payload) !== "app-frame") continue;'))
turn_facet = actor / "📦️packages/🟦️typescript/🖼️wire-turn/🔖️turn-result/🟦️.ts"
tail = live_lines(turn_facet, r"^export type \{ TypedOperationAckEvent.*$\n")
edit(turn_facet, replace(tail, tail + live_lines(turn_facet, r"^export \{ shellFolderArchiveReplyBytes \}.*$\n")))

for path in (runtime / "📥️folder-archive/🟦️.ts", runtime / "📥️folder-archive/🚪️mounted-turn/🟦️.ts"):
    outputs[checkout / path] = read(path)

contract = runtime / "🧷️handle-contract/🟦️.ts"
adapter = runtime / "🔗️channel-adapter/🟦️.ts"
loader = runtime / "🧩️module-loader/🟦️.ts"
for path in (contract, adapter, loader):
    new_import = live_lines(path, r"^import [^\n]*📥️folder-archive[^\n]*\n")
    edit(path, lambda content, new_import=new_import: content if new_import in content else new_import + content)
synced_block(contract, "  readonly loadAppDocumentArchive?:", "  /** 🔀️ Merges a read-back")
synced_block(adapter, "export async function adaptPluginHandle(", "  const handle = lease.handle;")
synced_block(adapter, "    loadAppDocumentArchive:", "    mergeAppDocumentArchive:")
edit(loader, replace(
    "  const richHandle = await adaptPluginHandle(pluginId, { handle, release: handle.dispose }, instances.requireActorId);",
    "  const richHandle = await adaptPluginHandle(pluginId, { handle, release: handle.dispose }, instances.requireActorId,\n"
    "    (instanceId, archive, signal, progress) => turns.holdNaturalSourceLane(instanceId, lane =>\n"
    "      transferMountedFolderArchiveV1(lane, instanceId, archive, signal, yieldPluginUiContinuation, progress)));",
))

state = host / "🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts"
edit(state, replace("  readonly openingReference: DocumentOpeningReference;", "  readonly openingReference: DocumentOpeningReference;\n  heldArchive?: Uint8Array;"))
borrow = host / "🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts"
old_task = '  type DocumentArchiveLoadTaskV1 = { readonly signal?: AbortSignal; readonly progress?: (status: DocumentArchiveLoadStatus) => void; readonly loadFailed?: (error: unknown) => void; readonly onCommitted?: (runtimeKey: string, entry: OpenDocumentSession) => Promise<void> };'
edit(borrow, replace(old_task, live_lines(borrow, r"^  type DocumentArchiveLoadTaskV1 = .*;$")))
edit(borrow, replace('    if (!plugin.loadAppDocumentArchive) throw new Error("document-backbone.archive-loader-unavailable");\n    const load = plugin.loadAppDocumentArchive;',
                     '    const load = task?.load ?? plugin.loadAppDocumentArchive;\n    if (!load) throw new Error("document-backbone.archive-loader-unavailable");'))
edit(borrow, replace('      load: (value: DocumentArchivePack) => loadDocumentArchive(plugin, program.instanceId, value, current, { signal, progress: showLoad }).finally(() => showLoad(null)),',
                     '      load: (value: DocumentArchivePack, load?: NonNullable<PluginWasmHandle["loadAppDocumentArchive"]>) => loadDocumentArchive(plugin, program.instanceId, value, current, { signal, load, progress: showLoad }).finally(() => showLoad(null)),'))
events = host / "🧵️backbone-worker/📬️document-event-messages/🟦️.ts"
edit(events, replace("import { isBrowserFolderPathV1 }", "import { browserFolderHasExclusiveWriterV1, isBrowserFolderPathV1 }"))
edit(events, replace("import { shownSyncStatusV1 }", "import { SAVED_DOCUMENT_MAXIMUM_BYTES_V1, shownSyncStatusV1 }"))
new_error_import = live_lines(events, r"^import \{ FolderArchiveTransferErrorV1 \}.*$\n")
edit(events, lambda content: content if new_error_import in content else new_error_import + content)
edit(events, replace("  const { event } = message;\n", "  const { event } = message;\n  if (event.kind === \"documentArchiveHeld\" || event.kind === \"documentArchiveReplaced\") entry.heldArchive = event.archive;\n"))
event_source = read(events)
archive_loader = event_source[event_source.index("        const loadFolder ="):event_source.index("        /** 🚪️ A folder document counts")]
archive_loader = re.sub(r"}, signal, \(phase, completed, total\) => \{.*?^\s+\}\);", "}, signal);", archive_loader, count=1, flags=re.M | re.S)
original_message = "        const outcome = await entry.readBack.archive(archive, held, { ...documentArchivePorts(entry.plugin, entry.session, held, entry.cancel?.signal), merge, cancelled: documentLoadCancelledV1, detach });"
current_message = "        const outcome = await entry.readBack.archive(archive, held, { ...ports, load: loadCommittedArchive, merge, cancelled: documentLoadCancelledV1, detach });"
loader_prefix = "        const ports = documentArchivePorts(entry.plugin, entry.session, held, entry.cancel?.signal);\n"
loader_block = re.compile(re.escape(loader_prefix) + r".*?" + re.escape(current_message), re.S)
updated = loader_prefix + archive_loader + current_message
edit(events, lambda content: replace(loader_block.search(content).group() if loader_block.search(content) else original_message, updated)(content))

for path, content in outputs.items():
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or path.read_text(encoding="utf-8") != content:
        path.write_text(content, encoding="utf-8")
