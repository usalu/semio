# Shared editor areas and input ownership

This ticket covers the renderer, shared controls and related editor contracts. Repository-wide parity remains unverified.

## Interaction and layout

- The document library, event feed and space administration use joined rows with wrapping labels and independently scrollable content. The library keeps keyboard focus through edits. Feed entries support native button activation. Administration panels have separate IDs, scoped focus, foldable member and invite sections and cancellable deletion.
- Shared frames receive an attribute with low-specificity relative positioning. It prevents inline positioning from overriding absolute or sticky layout when the stylesheet arrives later. Short text, painting and canvas windows no longer enforce oversized minimum heights. The text editor exposes the full diagnostic list in a bounded disclosure.
- Table headers, rows, virtual spacers and trailing actions use the same tracks. Pointer targets have a 24 px minimum and coarse pointers have a 44 px minimum. Frozen columns and row pitch are separate arguments. The template supports frozen columns but that optional count is not wired to every host.
- A tool is chosen for the app. A utility belongs to its window. The shell resolves utility labels through the app registry and displays the mounted window's roster. A delayed canvas answer cannot change the user's newer choice in another window. Commands retain their owner address in the common input path. Window actions carry the target window. A matching unreserved paste binding keeps native capture even if the command palette listens first.
- Input turns now queue alongside commit holds so a later press cannot overtake an earlier move. The updated tests reflect the runtime's existing rule that a busy instance must report idle before admission. This replaces a prior test expectation of release after a fixed poll count. The opening test now expects the first explicit idle answer, including a held poll, within the existing deadline. A continuously busy instance can still delay its own next commit.
- Swept row actions reject stale or incompatible members together. File selection uses the bounded reader. Inline data URLs use the existing incremental metadata cleaner, retaining compressed picture data. This does not certify external file references or all import paths.

## Editor rendering

The overview uses the shared rotated camera geometry, scene bounds and window-local session. It supports pointer capture, keyboard pan, faster shifted pan and Home. Colour filters have distinct IDs per window. World previews apply transformations in the node's local frame and refresh bounds on edited geometry. Camera ownership, typed buffers, picked texture coordinates, outgoing sessions and the authored-material checks were aligned across the canvas hosts. The Paint editing target validates its complete input set before starting either tool.

## Verification

| Scope | Result |
| --- | --- |
| Direct Bun runs across 205 selected files | 1,245 passed. Four DOM-dependent files ran with areas-dom.ts loaded before Testing Library. |
| Seven additional suites | 60 passed and two worker-cell checks failed. Temporary output was removed. |
| Canvas and related contracts | 234 tests in 51 canvas files and 38 tests in five focused files passed. These runs overlap the larger selection. |
| Document library in Chromium | Four passed with IndexedDB, 50 documents, keyboard edits, reload, language changes and a second tab. The startup fixture now supplies the required locale. |
| Focused ticket checks | All 17 passed. The table check includes six track cases and eleven input cases. The list check covers desktop and touch at 184, 375 and 1040 px, plus short hosts. |
| TypeScript | Eight errors in 1,113 selected sources in a 7,829-file program. All eight concern generated manifest fields. |

The ticket retains the executable checks. The list harness mounts React controls and uses substitutes for storage, host services, labels and map bounds. It exercises extracted diagnostics and host sizing independently of a full WebAssembly session. Independent checks use Chromium, Three.js, gl-matrix, PostCSS, SQLite, sharp, graphlib, jsdom and the repository fixtures. The focused scripts are list-areas, canvas-areas, alpha-check, sweep-check, utility-groups, editor-check, rig-check, rig-browser, navigation-check, viewport-types, viewport-check, table-check, canvas-check, document-check, held-check, board-check and ownership-check. Each uses the .cjs extension. Run areas-types.cjs with --renderer for the selected TypeScript diagnostics.

## Remaining work

- The Rust manifest declares utility_groups and repeat_merges. The generated TypeScript still lacks utilityGroups and repeatMerges. Six diagnostics involve the utility registry and two involve repeat handling. No generated source was edited by hand. The MCP run timed out during graph preparation. Live run 20261227T083453209Z-91552-a6jupn repeatedly restarted on stale inputs and owner failures. The owner-only retry 20261227T090445919Z-88261-1rlddv initially waited for the stage clone schema, then repeatedly waited for a slice worker and restarted after two worker exits with code 75. Both stalled CLI requests were interrupted before generation. The standalone script requires an admitted parent invocation. The repository blockers were reported.
- The worker-cell locale check cannot read the Rust UI engine module tree because the declared table-reveal.rs is missing. The worker output check requires the repository script provider environment. Direct Bun does not supply SEMIO_SCRIPT_PROVIDERS. The remaining two checks need the complete engine source and the admitted target.
- Native Windows, Linux, devcontainer, full application builds, other rendering backends and every editor configuration have not been independently verified. The shared worktree changed during the checks.
