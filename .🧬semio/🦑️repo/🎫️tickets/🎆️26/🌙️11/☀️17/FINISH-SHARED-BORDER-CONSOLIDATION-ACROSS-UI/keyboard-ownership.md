# Keyboard ownership and document covers

The previous goal turn made progress. This pass verified the shared shell and React renderer against the current worktree. Full monorepo consistency is still unproven.

## Changes

- Commands and repeated key edits now queue per shell. A held press records the plugin, app, document instance and window. The final step, release and next command run in order even when delivery is delayed. A checkpoint in a different program cannot commit the press. Document loading and merging wait for releases from the affected instance and recheck ownership before continuing.
- Controls, 3D paint, viewport events and refresh notifications share the same input queue within a shell. The queue is keyed by the stable root reference. A replacement publisher detaches cleanly. The shell can still accept cancellation while a command waits. A rejected edit drops the held input and reports it in the chosen language.
- Direct keyboard events route to the innermost registered editor. Events on the document or body follow the active shell. Typing in a field outside the editors stays there. Shortcut registration, engagement search, pane Escape handling, held controls and control hotkeys use the same test. Duplicate subscribers cannot unregister one another.
- The canvas and document library now use the same opening component. A redundant cover and its duplicate translations were removed. The shared cover hook limits keyboard interception, focus restoration and inert siblings to the covered editor. The guest recovery overlay is positioned inside the shell. Loading, handover, busy and recovery notices use shared borders. A scrollable status area keeps Cancel accessible even when a long title appears.
- The shared styling rule had overridden explicit control minimums and nested maximum heights. Its default height limits now live in the base layer. A touch button previously measured 25.56 CSS pixels despite requesting 44. It now meets the 44 pixel minimum. The narrow desktop case previously placed the bottom of Cancel at 263.94 in a 108 pixel host. It now fits the host.
- The utility choice comparison treats an unknown physical release as insufficient evidence to override a newer input sequence. Localized opening, cancellation and pending-input notices use the existing language resolver. Unsupported locales show the available translations together.

## Verification

| Evidence | Observed result |
| --- | --- |
| Focused Bun run of nine keyboard, barrier, command, paste, paint and loading test files | 51 passed, 237 expectations |
| Mounted shell tests using React, Testing Library and jsdom | 10 passed, 30 expectations including nested roots, detached controls, cancellation and focus |
| Document library, switching and busy-sign tests | 30 passed, 111 expectations including four browser tests |
| Chromium cover test using actual React controls and compiled Tailwind styles | 26 expectations passed across 184 × 108, 320 × 125 touch and 1040 × 480 hosts. Long names, adjacent edges, control height, external Escape and return focus were checked. |
| Broad renderer sweep during development | 1,258 passing tests across 206 files. Later focused checks overlap that sweep. |
| Further checks | List areas, board, rig, document, form, menu, table, held input, editor and navigation scripts passed. The editor script dispatches actual shortcut handlers with controlled dependencies. |
| TypeScript in the OS configuration | 1,117 selected sources in a 7,846-file program. Eight errors remain. Six involve the absent generated utilityGroups field and two the absent repeatMerges field. |

The ticket contains cover.tsx, cover.test.ts, areas-types.cjs, held-check.cjs and editor-check.cjs. The language-neutral documents, roots, shells, covers, layouts and labels cases remain with the tests. The browser check bundles its entry in memory and uses local request interception.

## Remaining scope

- The browser tests mount real controls with separate opening stores. The full document library still uses module-level switching and opening stores. Simultaneous independent library sessions in one page have not been verified. These tests do not establish parity across all app manifests, native rendering backends or operating systems.
- The previous worker-cell checks still require the missing Rust table-reveal.rs module and an admitted repository script environment. The missing file was confirmed again.
- The owner-only framework generator was retried using snapshot input with workers disabled. The repository MCP request timed out after 300 seconds waiting for capacity. The process for run 20261227T093941147Z-71466-9zkiix was gone on recheck. The blocker was reported. No generated types were edited manually.
