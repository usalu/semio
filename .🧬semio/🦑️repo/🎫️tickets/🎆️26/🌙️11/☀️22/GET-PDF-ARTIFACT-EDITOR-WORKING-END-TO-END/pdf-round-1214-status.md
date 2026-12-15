# PDF Editor Round 14 December 2026

## Where it stands

The PDF 1.7 editor runs end to end in the browser on the live tree through the native dev host (`serve-pdf-native.sh`, port 6260).

Journey #3 (en and de) passed 34 checks and failed 6:

- **Passed:** new document, title and text, Save, reopen, the range fault, open a real PDF, edit, incremental Save and reopen, export and import, the page strip keyboard accessibility, and page operations (insert page, rectangle, text, rotation, Save, reopen).
- **Failed:** the two Details steps, and the thumbnail-drag reopen with its console check (two checks per language).

The third-party oracle (pymupdf 1.26.7 and pypdf) validated all 10 saved PDFs, with exact xref offsets and the expected pages, titles and texts.

The thumbnail-drag reopen is fixed. Its rerun passes in both languages. The two remaining console warnings disappear once the wasm is rebuilt with the Rust thumbnail-domain fix (see below). The Details form is in repair.

## Fixes this round

**Install path without a fleet store**
- `🟢️green` publication: no `storeRoot` now means `unfleeted`, a bilingual notice, and exit 0.
- Installation harness: added the missing `publishNativeAfterInstallV1` port, plus a new `publish-native.test.ts`.

**Fleet setup wait**
- The wait is bounded: the maximum is 600 s, and an unrestorable `stored` record falls back to a local build at once.
- Polling has a 1 s floor, and the notice is throttled to one per 60 s. This removes the 35k-line hot loop.
- The setup runner recognises a missing output by the typed error key, not by message text.

**Native storage bootstrap**
- `existingChargePolicyV1` now observes the canonical partition image (`repositoryCachePartitionNativeImageV1`), which fixes "Exact canonical Native image required".
- Removed a stray diagnostic `appendFileSync` to a scratch path from `💾️storage/🎟️owner/🟦️.ts`.

**Sourcing workspace**
- The nested Cargo workspace is now complete: member `package.workspace` paths, the hub exclude, the profile policy, and the inherited `workspace.dependencies`.
- Helper script: `complete-nested-workspace-deps.py`.

**Shell and module graph**
- Removed the duplicate `sessionRef` binding in `dock-assembly`.
- Restored `TreeNestedProvider`.
- Implemented `surfaceKindSceneFromLanes`.
- Restored and updated the pointer lane (frame coalescer, lasso path, gesture overflow). The local-drag vitest agrees with it, and the dead `decimatePath` was removed.
- `scan-export-graph.ts` checks every named import of the served module graph. It reports 0 missing across 1622 modules.

**Thumbnail reopen**
- A reserved job whose completion turn faults without attribution now settles its typed operation as a refusal. It used to hold the session for 30 s and block the reopen admission.
- The PDF thumbnail window declares the object interaction domain. This is in Rust and goes into the next wasm build.
- The pypdf message "Xref table not zero-indexed" is normal for incremental sections. It is not a writer defect.

**Native build retries**
- The admission tempfail and disk-full retries had been dead: they matched on message text, but the failure became a typed `RepoErrorV1`.
- Both now key on typed `cause` evidence that is declared in the admission schema.

## Open

- The Details form does not render the `setSnapshotValue` `path` argument. An agent is repairing it.
- The official `dev playground stdio-pdf-1-7 react prototype` route is rebuilding the descriptor emitter. A final launch on a snapshot that includes the Rust thumbnail fix is still needed, followed by the en and de journey on it.
- The PDF Rust gates (16 crates) are running.

Runbook: [JOURNEY-RUNBOOK-1214.md](JOURNEY-RUNBOOK-1214.md)
