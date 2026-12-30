from pathlib import Path

root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
shell=root/"📚️DocumentLibrary/🪝️shell/🟦️.tsx"
scope=root/"🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
original=shell.read_text()
s=original
def change(old,new):
 global s
 if s.count(old)!=1: raise RuntimeError("Unexpected shell source: "+old[:100])
 s=s.replace(old,new)
change("browserLibraryV1, documentFileV1, storedDocumentFileV1","browserLibraryV1, storedDocumentFileV1")
change("createCreatedDocumentsV1, openBrowserDocumentV1,","createCreatedDocumentsV1, duplicateBrowserDocumentV1, openBrowserDocumentCopyV1, openBrowserRetainedCopyV1, openBrowserDocumentV1,")
change("archiveDeclaresByteFilesV1, readArchiveByteReferencesV1","archiveDeclaresByteFilesV1, inspectPortableArchiveV1, readArchiveByteReferencesV1")
change("import { BrowserSaveStateV1 }", "import { visitUnstoredCopyFilesV1 } from \"../💾️save-notice/unstored-copy.ts\";\nimport { saveUnstoredPortableV1 } from \"../💾️save-notice/unstored-recovery.ts\";\nimport { BrowserSaveStateV1 }")
change("import { beyondStorageV1, storageLimitV1 }", "import { beyondStorageV1, selectPresentArchiveV1, storageLimitV1 }")
change("  readArchive?(key: string, signal: AbortSignal): Promise<Uint8Array>;", "  readArchive?(key: string, signal: AbortSignal): Promise<Uint8Array>;\n  exportPortable?(handle: PluginWasmHandle, instanceId: number): Promise<\"saved\" | \"failed\" | \"too-large\">;")
change("const instanceId = await handle.createApp(app.id, browserActorV1());", "const instanceId = await handle.createApp(app.id, browserActorV1(), task.signal);")
change("      archive: async () => {\n        const present", "      copy: handle.copyAppDocumentArchive ? async (archive, signal) => {\n        await handle.copyAppDocumentArchive!(instanceId, decodeDocumentArchiveBytes(archive), signal, (status) => task.progress(status.completed, status.total));\n      } : undefined,\n      archive: async () => {\n        const present")
change("          create={(signal) => opening(documentLibraryTextV1(locale, \"untitled\"), signal, (port, cancel) => {", "          duplicate={async (entry, name, signal) => {\n            const bound = host;\n            if (bound === null) throw new Error(\"browser-document.shell-retired\");\n            let copied: string | undefined;\n            await bound.transfer(name, signal, async (task) => {\n              copied = await duplicateBrowserDocumentV1({ start: schema => startShellProgramV1(bound, schema, name, task, \"editor\", () => {}) }, ready.library, entry.id, name, task.signal);\n            });\n            if (copied === undefined) throw new Error(\"browser-document.copy-not-initialized\");\n            return copied;\n          }}\n          create={(signal) => opening(documentLibraryTextV1(locale, \"untitled\"), signal, (port, cancel) => {")
change("      await freshHistoryV1({\n        fresh:", "      await freshHistoryV1({\n        current: () => active === document && state.activeId === id && host?.currentProgram(document.handle, document.app, document.instanceId) === true,\n        discard: async key => { await library.remove(key); await library.purge(key); },\n        fresh:")
change("          await library.remove(key);\n          throw new Error(`browser-document.not-stored: ${written.reason}`);", "          await library.remove(key);\n          await library.purge(key);\n          throw new Error(`browser-document.not-stored: ${written.reason}`);")
change("        open: (key) => openInShell(name, signal, async (port, cancel, roleOf) => {\n          const kept", "        open: (key, assertCurrent) => openInShell(name, signal, async (port, cancel, roleOf) => {\n          assertCurrent();\n          const kept")
change("          await roleOf(key);\n          await openBrowserDocumentV1(port, kept, cancel);", "          await roleOf(key);\n          assertCurrent();\n          await openBrowserDocumentV1(port, kept, cancel);")
change('''    if (state.unstored) {
      const name = documentLibraryTextV1(locale, "untitled"), archive = encodeDocumentArchiveBytes(await active!.handle.readAppDocumentArchive!(active!.instanceId, new AbortController().signal));
      return { name, bytes: await documentFileV1({ name, schema: "" }, archive, []) };
    }
''','''    if (state.unstored) throw new Error("browser-document.unstored-file-unavailable");
''')
change('''    const present = shown === undefined || beyondStorageV1(shown) ? undefined : { archive: shown, references: references(id), name, schema: entry?.schema ?? "" };''','''    const selected = selectPresentArchiveV1(shown, state.unsaved !== false);
    const present = selected === undefined ? undefined : { archive: selected, references: references(id), name, schema: entry?.schema ?? "" };''')
change('''    const { library } = await browserSession(), copy = await library.open((await presentFile(locale)).bytes);
    const entry = (await library.list()).find((row) => row.id === copy)!;
    await openInShell(entry.name, new AbortController().signal, async (port, signal, roleOf) => { await roleOf(copy); await openBrowserDocumentV1(port, entry, signal); return copy; });''','''    const { library, blobs } = await browserSession(), source = active, bound = host;
    const unstored = state.unstored;
    const file = unstored ? undefined : await presentFile(locale);
    const name = file?.name ?? documentLibraryTextV1(locale, "untitled");
    await openInShell(name, new AbortController().signal, async (port, signal, roleOf) => {
      const authorize = async (id: string) => { await roleOf(id); return true; };
      if (!unstored) return openBrowserDocumentCopyV1(port, library, file!.bytes, signal, () => {}, authorize);
      if (!source || !bound || !source.handle.readAppDocumentArchive) throw new Error("browser-document.archive-unavailable");
      const current = () => { signal.throwIfAborted(); if (active !== source || !bound.currentProgram(source.handle, source.app, source.instanceId)) throw new Error("browser-document.source-retired"); };
      current();
      const archive = await source.handle.readAppDocumentArchive(source.instanceId, signal);
      current();
      const references = await inspectPortableArchiveV1(source.handle, source.app, archive, { signal });
      current();
      return openBrowserRetainedCopyV1(port, library, { name, schema: source.app.io?.artifactSchema ?? "", archive: encodeDocumentArchiveBytes(archive) }, hold => visitUnstoredCopyFilesV1(references, blobs, hold, signal, current), signal, () => {}, authorize, current);
    });''')
change("      const file = await presentFile(locale);\n      await saveBrowserFileV1", "      if (view.unstored) { if (!await saveUnstoredPortableV1(active, host?.exportPortable)) throw new Error(\"browser-document.portable-export-failed\"); return; }\n      const file = await presentFile(locale);\n      await saveBrowserFileV1")
change('''    const failed = (doing: string) => (error: unknown) => console.error(`[os-shell] ${doing} failed`, error);''','''    const failed = (doing: string, word: "copyFailed" | "saveFileFailed") => (error: unknown) => { console.error(`[os-shell] ${doing} failed`, error); host?.notify?.(documentLibraryTextV1(locale, word)); };''')
change('failed("saving the document as a file")','failed("saving the document as a file", "saveFileFailed")')
change('failed("opening the document as a copy")','failed("opening the document as a copy", "copyFailed")')
original_scope=scope.read_text()
t=original_scope
old="    transfer: async (name, signal, run) => {"
if t.count(old)!=1: raise RuntimeError("Unexpected transfer scope source")
t=t.replace(old,"    exportPortable: async (handle, instanceId) => {\n      const owned = documentTransferTarget();\n      if (owned === null || owned.handle !== handle || owned.target.instanceId !== instanceId) return \"failed\";\n      return exportDocumentArchive(owned);\n    },\n"+old)
if shell.read_text()!=original or scope.read_text()!=original_scope: raise RuntimeError("Live source changed during preparation")
shell.write_text(s)
scope.write_text(t)
