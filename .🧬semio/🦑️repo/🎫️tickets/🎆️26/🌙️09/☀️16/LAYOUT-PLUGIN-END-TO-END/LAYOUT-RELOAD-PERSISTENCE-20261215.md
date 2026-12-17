# Layout reload persistence (2026-12-15)

## Cause
Nothing persisted the Layout document. It was not a lost event or a re-seed. The playground session never had a store-worker document at all:
- The Demo example is loaded into the plugin instance by `setActiveExample` (`Effect::LoadDocument`). The instance is documentless for the shell, so no `open` request reaches `🏪️store/👷️worker`. The only worker traffic on a booted page is the `os.config` facet (`/semio-backbone?...documentId=os.config`).
- Persistence in the shell is the folder lane (`FolderArchivePersistenceV1`: every published batch writes the archive to the dev data folder; the first read of an absent folder writes the current archive; a later boot restores it). It starts only from an explicit gesture (`attachSyncTarget` from the sync card, or the "Reconnect folder" button). `resolveDocumentOpeningBindings` is `[]` without a space.
- No IndexedDB or OPFS lane exists in the framework for documents (only the wasm module cache uses IndexedDB). The page does have the data dir (`VITE_S_DATA_DIR`, folder `.cache/b/s/m/persistent/development/m/data/s/<id>/os` is already used for `os.config`), so no restart or new transport is needed.
- The identity is fresh on each boot, which the existing remembered-folder facet (`os.config.local-folders`) already handles: the reconnect adopts the remembered document id.

No lost-version merge was needed: `.cache/f/lost` holds nothing for these pieces.

## Fix (TypeScript only, served from disk)
Local-first autosave without a gesture, built from the existing parts:
- `ShellHost/📎️local-folders/🟦️.tsx`: new pure `localFolderAutoPersistenceV1(dataDir, bindings, identity, attached)`. It answers `reconnect` (the program's remembered folder, adopting its identity), `attach` (`<dataDir>/os/autosave/<plugin>-<app>`), or `null` (no data folder, no document identity, or the document or its remembered one is already attached).
- `ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`: an effect in `useCloseDocumentState` runs that decision once per `(plugin, instance, document)` for the focused program and calls the existing `attachSyncTarget` (so `rememberLocalFolder`, the folder read-back and the archive restore are the existing code paths). It does not run in host mode (`core.hostMode`), where a program's document is kept explicitly through the local catalog.

## Tests
- `ShellHost/📎️local-folders/🧪️tests/💾️autosave/🔣️.json` (language-agnostic corpus, 8 rows) and `autosave.test.ts`.
- `repo test-file .../💾️autosave/autosave.test.ts --language=en`: 8 pass. The corpus is hand-derived; no third-party library oracle exists for this decision.
- `repo typecheck --no-importers` on both changed files: passed (83 unrelated errors elsewhere not counted).

## Probe
`claude-layout-acceptance.mjs`: `SOFT` is empty. A10 now records the tree, waits 4 s, reloads, waits for the restored tree (up to 60 s) and asserts that the added frame (`ctx.newFrame`), the added page (`ctx.newPage`, minted id, no more `page-3`) and the exact frame and page id lists are back. Each run starts a fresh browser context (empty localStorage, so no remembered folder) and each new document gets its own unique folder id, so every run starts from the Demo example.
- Subset run (`A1,A3,A7,A10`): pass=4 fail=0, `frames 4->4 pages 3->3 newFrame survived=true newPage survived=true`.
- Helper: `claude-layout-storage-dump.mjs` (storage and request forensics).
- Full run (`🗑️generated/claude/acceptance-persist-full`): A1 to A11 all pass, pass=11 fail=0, A10 hard.

## Restart
Not needed: TypeScript only, served fresh from disk on reload.

## Open points
- A second tab of the same context reconnects the same folder (same program) and sees the edited document.
- Hub and host-mode programs are unchanged.
