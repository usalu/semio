# UI merge of the held files

`R/` is `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/`. Originals are in `merge/originals` (`index.tsv`).

## Result

- React shell links: yes. wgpu shell links: yes (frame-worker, browser-boot, renderer-boot, plugin-bridge, browser-host).
- `🎯️targets/🧊️wgpu/👷️plugin-store-worker/🟦️.ts` is missing on this Mac (listed as not yet sent in ticket LOGICAL-CHANGE-SETS, `unsent/g1-m11.md`); the full wgpu package build needs it.

| File | Conflicts | Decision |
|---|---|---|
| `🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` | 2 | merged: both new labels (inputNotTaken, inputRefused) |
| `🔨️modules/🖱️ui/🧱️elements/🌳️Tree/⌨️roving/🟦️.ts` | 4 | LEFT: rival designs (local paged walk over unloaded rows with `moves`; incoming nested-tree ownership, multi-selection, `seek`) |
| `🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎯️focus/🟦️.ts` | 3 | LEFT: rival designs, goes with roving |
| `🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx` | 1 | LEFT: goes with roving/focus (needs both `treeOwns` and the pending-move check) |
| `🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx` | 1 | merged: both label types |
| `🔨️modules/🖱️ui/🧱️elements/🔝️Navbar/🟦️.tsx` | 5 | LEFT: rival layout designs (local fitted width / scroll rail; incoming panel-aware scroll box) |
| `🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🪜️submenu/🟦️.tsx` | 1 | merged: incoming `div` row, local `key` |
| `🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx` | 9 | LEFT as instructed: rival designs; importers need nothing more |
| `🔨️modules/🖱️ui/🧱️elements/🪜️Stepper/🧪️tests/🧩️component/🟦️.tsx` | 1 | merged: tests of both sides |
| `R/🎬️media/📤️file/🟦️.ts` | 1 | merged: local chosen file extension inside incoming cancellable sink opening |
| `R/🎯️targets/🧊️wgpu/🎞️frame-worker/🔗️linked-artifacts/🟦️.ts` | 2 | LEFT: local is a rewrite (readWgpuKeptArchiveV1, linkedWgpuHandleV1), incoming only renames; local's 🟦️.ts test passes, 🟦️.test.ts fails (fixture lacks `link`) |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🟦️.ts` | 3 | merged: incoming (linked reads wiring identical to local; local's report message replaced by incoming's) |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔗️linked-read/🟦️.ts` | 3 | LEFT: two bookkeeping designs; its tests pass with local |
| `R/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts` | 1 | merged: incoming test rows (input and numberStepper) |
| `R/🧪️tests/🎯️input-ledger/🟦️.ts` | 6 | merged: incoming tool-register signature and independent-shell law, local toolCell; dropped local partial `program` superseded by incoming full one |
| `R/🧪️tests/💾️natural-scope/🟦️.tsx` | 2 | merged: local rootRef plus incoming browser-write-gone stub |
| `R/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts` | 5 | LEFT: rival picks (local returns world point; incoming BVH with distance and normal); test 'instance matrix places the triangles' fails |
| `R/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/refused-commit.test.ts` | 1 | merged: local catalogue-sentence law plus incoming quiet law |
| `R/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts` | 1 | merged: incoming current() and media-type normalisation, local path check and longest-suffix match |
| `R/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔸️auto-checkin-scheduler/🟦️.tsx` | 3 | merged: incoming hub-session/site logic plus local `locks.hub` |
| `R/🧱️elements/🏛️ShellHost/✅️check-in-sync/🟦️.tsx` | 1 | merged: both props |
| `R/🧱️elements/🏛️ShellHost/🎚️shell-model/🟦️.tsx` | 2 | merged: incoming notice and technical details; local row layout (shrink-0) and reload button |
| `R/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts` | 12 | merged: incoming held-release design (registerHeldReleaseSourceV1, held(): Promise, signal, snapshot wait); local catalogue fault sentence kept; local `afterRelease` and boolean `held()` replaced; turns without a busy lane are no longer counted by gestureTurnRunningV1; shortcut capture keeps an explicit targetProgram (port for shortcut-capture.test.ts) |
| `R/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx` | 6 | merged: incoming PendingPicture, gesture blur and content layout; local LostInstanceBody around the media owner; content layout restored on extra-instance surfaces |
| `R/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🧪️tests/🟦️.tsx` | 2 | merged: tests of both sides |
| `R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` | 1 | merged: imports of both |
| `R/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts` | 1 | merged: incoming `first` refresh plus local lost-instance fault catch |
| `R/🧱️elements/🏛️ShellHost/🔗️linked-artifact-source/🟦️.ts` | 3 | merged: incoming signals, local optional `drain` |
| `R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts` | 1 | merged: incoming history-block check before announcing, local historyOverDraftsV1 |
| `R/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx` | 4 | merged: incoming site/shell-menu logic plus local `locks.hub` |
| `R/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟦️.tsx` | 1 | merged: incoming plus `locks`; dispatchShellMenuAction removed by incoming |
| `R/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` | 20 | LEFT: 20 conflicts, rival input designs (local locale typing/refusal mark/recent colours; incoming HexColourField/refused edit) |
| `R/🧱️elements/🗣️Interpreter/🎛️control-port/container.tsx` | 1 | merged: local hug stacking plus incoming wrap/min height |
| `R/🧱️elements/🗣️Interpreter/🖼️surface-views/🟦️.tsx` | 1 | merged: incoming (SurfaceAccessibilityShell moved to ♿️surface-shell) |
| `R/🧱️elements/🗣️Interpreter/🧪️tests/🧪️input-kinds/🟦️.tsx` | 1 | LEFT: goes with input-views |
| `R/🧱️elements/🗣️Interpreter/🧪️tests/🧪️unknown-component-placeholder/🟦️.tsx` | 2 | LEFT: goes with input-views |
| `R/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts` | 0 | no conflicts, untouched |
| `R/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx` | 1 | merged: hub command locked for locks.hub or static site |

## Tests

- release-acceptance: 15 pass, 0 fail (before: the React link case failed).
- Group plugin tests, group-plan, atomic hub group committed/ack: all pass.
- vitest, 53 files next to the changed files: 49 failed, 1287 passed. With the pre-merge originals loaded instead: 202 failed, 1110 passed of 1312. The only failure not in the baseline is the incoming row `numberStepper · escape cancels the open press` in continuous-gesture-lane.
- Remaining failing files: ContextMenu (6), Stepper (4), editable-controls (15), continuous-gesture-lane (9), row-action-admission (6), ink-canvas (1), driver-editor (1), multi-touch (1), emitter-views (2, still expects the old return shape of applySetActiveToolEffect), notice-retry (1), selection-focus (1), staged-arg-controls (1), window-panes rail (1, Playwright browser not installed).
- bun tests: all pass except canvas-surface-labels (label key `canvasSurface` absent on every side of content-hosts), wgpu linked-artifacts `🟦️.test.ts` (5) and surface instance-matrix (1).

## Trap seen

A conflict-free hunk can still mix two designs: diff3 kept local's removal of `active = null` and local's `afterRelease` next to the incoming lane. Compare each merged file with the incoming blob; the difference must be exactly local's own changes.
