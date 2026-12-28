# Window menus, pane eligibility and grid input

## Ownership

Web search and context menus now resolve the mounted window’s kind through the dock’s instance map. Direct actions carry the full window ID through the input ledger. Forms open in that pane. Activation rechecks the program, mount and current action list. Context menu events belong to the nearest shell. A menu in another shell cannot claim the event. An unaddressed chrome event can use the active pane.

Native menu entries resolve the mounted kind and carry structured window and action IDs, preserving spawned IDs containing double colons. Pointer and keyboard activation use the same descriptor handler. Commands keep app dispatch. Both pane resolvers exclude viewer mutations. The shared window-menu and pane-eligibility fixtures cover the distinction. The scope of this pass is menu and pane routing. It does not certify every editor’s tool or utility lifecycle.

## Grid

The interpreter uses shared pitch, frozen bands, logical scrolling and cell navigation. Grid tracks include the streamed spacers before row actions. Controls stretch to the cell edges. Label padding remains on text. A folded table waits for measurable dimensions before revealing the active selection. Passive reveals preserve focus. The tests use the canonical four numeric fields of the Rust and TypeScript cell ID format.

The shell associates the native press with its input queue. Grid picks and drag extensions wait for preceding paste turns, and a release ends the drag in order. Editable presses retain the browser’s native caret event. Detached and replaced targets cannot receive a queued pick. Three missing fixture files were authored from the consuming tests, along with a missing pending-paste case. The keyboard and direction fixtures run against mounted grids.

## Verification

- Ticket configuration vitest-pane-context.config.ts passed 381 tests across seven files, including menu, pane, held-command, window scope and interpreter cases. The run logged React act environment warnings.
- table-check.cjs passed six track and fourteen key ownership checks. grid-flow.cjs passed 24 Chromium cases. table-browser.cjs passed six combinations of device scale and pointer size. These checks cover isolated layouts, not full application screenshots.
- pane-parse.cjs parsed eleven Rust sources with Tree-sitter. The native test request ended with exit 130 while awaiting capacity, run 20261227T122529904Z-97883-ugrvkb. The later host sample still had negative headroom. Compilation and native execution remain unverified.
- areas-types.cjs selected 1,157 sources in a 7,939-file program. Eight errors remain from missing utilityGroups and repeatMerges in generated declarations. Generation must succeed before the affected type checks can be certified.
- This is a shared worktree snapshot. Full editor-by-editor UI, cross-platform builds, native interaction coverage and repository-wide consistency remain open. See selection-reveal.md, window-ownership.md and editor-ownership.md for related checks.
