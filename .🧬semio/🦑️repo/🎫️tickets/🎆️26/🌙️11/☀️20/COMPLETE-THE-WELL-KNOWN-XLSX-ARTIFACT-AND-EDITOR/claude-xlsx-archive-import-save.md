# XLSX: Save File after Import Document (2026-11-30)

Bug (`claude-browser-history-e2e.md` section 4, item 1): after `importArtifactDocument` of an exported `.semio-archive`, `Save File` failed with `natural-file.archive-not-persisted`.

## Trace

1. `importDocumentArchiveOnce` (`🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`) creates a fresh instance (`#4`), loads the archive with `loadAppDocumentArchive` and publishes it with `publishOpenedProgram`. It does not keep the document (no catalog entry, no folder lane, no attachment): that is deliberate, the docstring says the import opens "a NEW document" and leaves the focused one untouched.
2. The loaded instance keeps the archive's own document identity (`readAppDocumentIdentity.parent_document_id` is the store envelope id, signed into every envelope; it cannot be re-identified). The imported copy therefore has the SAME identity `X` as the exported document, whose instance (`#3`) is still open and attached.
3. `saveNaturalFile` sees no attached session for `#4`, calls `keepOrReattachProgramDocument`, which finds `X` already kept (by `#3`) and calls `writeLocalDocumentRef.current`. That write begins with `if (openDocumentSessionsRef.current.has(documentId)) return false;`, because `#3` holds `X`. The caller turns the `false` into `natural-file.archive-not-persisted`.

Evidence (temporary `console.warn` probe, removed): the second write logged `sessions=[["01a2...", 3, "s.stdio.xlsx@ecma-376/transitional#editor", ...]]` while the saving instance was `#4`.

The original theory in the history report (no shell re-render while the History panel is raised) is a separate rendering issue; it is not the cause of the save failure.

## Root cause

A detached copy (an imported archive whose document identity another live instance already holds) was routed through the "keep the document" path. Keeping would write the copy's archive over the holder's persisted lane, which is wrong (two writers for one identity, the holder's later history would be replaced) and is refused by the write guard. The natural file export does not need the keep at all.

## Fix

- New `🏛️ShellHost/🗂️local-catalog/🪞️detached-copy/🟦️.ts`:
  - `documentHeldByAnotherInstanceV1(sessions, plugin, instanceId, documentId)`: whether an attached session of another instance holds the identity.
  - `readDetachedDocumentArchiveV1(plugin, instanceId, documentId)`: the instance's own encoded archive, `null` when its identity changed during the read, a named refusal when the plugin has no readers.
- `saveNaturalFile` (`🔶️scope/🟦️.tsx`): an unattached instance whose identity is held elsewhere skips `keepOrReattachProgramDocument` and `persistAttachedProgramDocument`. Its expected archive is its own archive; `verifyDelivery` re-reads the instance archive after the media export and refuses (`natural-file.saved-revision-changed`) when it differs, exactly as the attached path does against the folder-verified archive. The natural xlsx bytes are exported from the imported instance (`exportAppMedia`), so the file is the imported document's state including its history.
- An unattached instance whose identity is NOT held elsewhere keeps its existing keep-then-export route (unchanged).

## Tests

- `🏛️ShellHost/🗂️local-catalog/🪞️detached-copy/🧪️tests/🟦️.test.ts` (bun, 5 tests): holder detection (other instance, other plugin, itself, other document, none), the detached archive equals `encodeDocumentArchiveBytes` of the instance archive, identity change during the read yields `null`, missing readers are refused by name. Run: `repo test-file <path>` -> 5 pass, 0 fail, exit 0.
- Browser: `claude-archive-save-probe.ts` (open Formulas.xlsx, A1=11, export archive, A1=-1, import, Save File). Before the fix: `file-save-failed`, no download. After: `file-saved`, download `xlsx-...xlsx`.
- Full journey: `e2e-history.ts en|de` (`archive:save-after-import`, `archive:saved-file-oracle`, the file judged by the openpyxl oracle, `e2e-oracle.py`); see Results.

## Not done

- No wasm rebuild: the fix is TypeScript only and served by the dev server directly; no Rust or guest code changed.
- `repo typecheck` could not judge the touched files: its generated-input step `@semio-tech/assets:build` ended with status 1 (`Bounded physical current reset intent required`), unrelated to the change. The dev server's transform and the bun test compiled the files.
- The Rust wgpu shell's archive import (`🐚️Shell/.../🖐️pointer/🎬️shell-actions/🦀️.rs`) was not changed or exercised.

## Results

See the end of this file (filled in after the browser runs).

### Browser results (served dev server 6073, TypeScript only, no wasm rebuild)

| Run | Exit | Import step | Save step |
|---|---|---|---|
| `claude-archive-save-probe.ts` before the fix | 0 | imported | `file-save-failed`, no download (`archive-not-persisted`) |
| `claude-archive-save-probe.ts` after the fix | 0 | imported | `file-saved`; openpyxl oracle on the file: Calc A1=11 (the exported state, not the later edit -1), A2=3, sheets `Calc`, `Other` |
| `e2e-history.ts en` (65 checks, 54 pass) | 1 | `archive:import-notice` PASS, `import-opens-new-document` PASS, `import-renders-with-history-panel-open` PASS | `save:imported.xlsx` PASS (download) |
| `e2e-history.ts de` (65 checks, 58 pass) | 1 | same PASS | `save:imported.xlsx` PASS, `archive:saved-file-oracle` PASS (openpyxl A1=11 = the imported document) |

The nonzero exits are other, pre-existing failures of the same journey (alternatives, history edit, withdraw/restore, edit `A2` dirty checks). `archive:import-restores-document` fails in both languages for a separate reason: the journey exports while an alternative/checkpoint view shows A1=2 and A2=999/3, whereas the archive holds the head state (A1=11), which the import and the saved file agree on. I changed the journey's oracle assertion (`e2e-history.ts`) to compare the saved file with the imported document's grid (the `en` run above used the previous assertion, hence its oracle FAIL against the exported view; the `de` run used the new one). `import-restores-document` is left as a real, reported check.

Transient: a concurrent edit of `🏛️ShellHost/🧩️shell-core-state/🟦️.ts` (not mine) made the shell crash on boot (`parsePanelState` of an undefined `viewState` in `scoped`) for roughly 30 minutes; runs were repeated after it cleared.

Probes (`claude-archive-save-probe.ts`, `claude-archive-boot-probe.ts`) stay in the ticket as inputs.
