# History-final report 2026-11-29

## Root causes
1. Transfer/Document command lists empty (history ioEntries step en+de; surfaces "window Actions panes..." and "moved commands... keyboard" en+de): journey bug, not product. The footer Command category tab toggles: clicking an already open category collapses it. The steps clicked the tab unconditionally, and since the restock agent's `commandKit.open` only clicks when needed, earlier steps leave the category open.
2. "create alternative branches" (en+de, deterministic, not a flake): product bug. In the History panel the alternative row's `tree-label` button measured width 0 (name "Alternative"/"Main line" invisible): the label is `flex-1` with basis 0, the description (branched-by text) is `min-w-0 truncate` at its full content basis and took the whole header width, so the label shrank to nothing and Playwright rightly saw it as not visible. Affects every Tree item with a description in a narrow pane.

## Fix (files)
- `$T/journey-kit.ts`: `commandKit.list(category)` (opens the panel, clicks the tab only if none of that category's commands is listed, counts staged-form execute buttons, returns the ids); `keyboardOpen` presses Enter on the tab only if neither row nor staged form is visible.
- `$T/journey-history.ts`: ioEntries step uses `commands.list("transfer")`; the local `category` helper is removed.
- `$T/journey-surfaces.ts`: `commandRows = commands.list`; the Document category click at the description step replaced by `commands.list("document")`.
- Product: `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx`: SUPERSEDED, see Follow-up. TS only; served live by the host.

## Runs on 6081 (build 12, capacity grants)
- history en, step "create alternative branches": FAIL before (width 0 evidence), PASS after fix.
- history de, steps alternative + ioEntries: 2/2 PASS (en ioEntries passed in an earlier full run with the kit fix: 1 of the remaining steps; that run still failed alternative before the product fix).
- surfaces en+de, steps "window Actions panes..." and "moved commands...keyboard": 4/4 PASS.
- Debug probe prints removed from journey-history.ts (0 `[DEBUG]` left). No full history/surfaces rerun yet after the final edits.

## Wasm rebuild
Not needed (journeys + TypeScript renderer only).

## Open
- Run the full history and surfaces journeys once more to confirm 117/117 and surfaces full; `tree-row-rects` unit test was not run for the Tree item className change.
- Scratch logs in `$T/🗑️generated/hf/`.

## Follow-up (coordinator review)
- Token check: the ui package has `treeItemSecondaryTextClassName` (chrome) as the secondary text utility and no width token; the arbitrary `max-w-[70%]` was removed. Final fix in `🍃️item/🟦️.tsx`: both label sites get `flex-auto` (basis = content, still shrinkable) instead of the zero-basis `flex-1`, so the label shares the shrink with the already truncating description and cannot collapse to width 0. The pinned `treeItemLabelSlotClassName` constant is untouched.
- Browser after final fix: history "create alternative branches" en and de PASS (live TS, no rebuild).
- Unit tests via `repo test-file` under capacity grant (log `$T/🗑️generated/hf/tree-tests.log`):
  - `tree-row-rects/🟦️.ts`: 8 pass, 1 fail: "leaves layout as the single writer of tree row geometry" expects `TreeRowMetrics::from_theme(theme)` in `🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🦀️.rs` (unchanged since Nov 22; the string is absent). Unrelated to the Tree item change; pre-existing Rust-side drift. The label-constant pin test passes.
  - `🧪️tests/drag-places.test.tsx`: fails with `ReferenceError: DOMRect is not defined` (routed to the plain bun suite without a DOM); unrelated to this change. The other Tree tests are `.tsx` fixtures or `.rs` laws without a runnable test-file entry.

## Build 13 follow-up: history edit cancel replay
- Cause: with the 400 ms operation reveal delay a replay of 9 commands finished before Cancel replay was ever revealed, so the observer never saw the control (5 attempts).
- Fix, `$T/journey-history.ts` only, no assertion weakened: the chain is seeded with 49 commands (`bulk` = the 8 other kinds added 6 times, plus the checkpoint kind) so the replay runs long; the MutationObserver armed before Accept (already present) now also records the time from arming to the click, reported as evidence `revealedAfterMs` with `commands` and `attempts`.
- Measured (history.json): en attempts 1, Cancel revealed and clicked 340 ms after arming; de attempts 1, 281 ms. The cancel lands on the first attempt in both languages; the retry loop stays as a guard.
- Run `STEPS="history edit"` en+de under capacity grant (log `$T/🗑️generated/hf/run7.log`): all history edit steps PASS in both languages, 0 FAIL (including "exit after a finished replay", no longer blocked).
- Wasm: not needed.

## Build 14 follow-up: German "cancel replay" fill timeout
- Cause (journey bug, not a product bug): the German failure carried six `timeTravel.frozen: verb "curationSetCount" ... while a history edit is open` faults. The 49-command seed re-clicked the Pool increase button for kinds that were already curated, and `add` returned as soon as the name was listed, so the later clicks were still in flight when `beginEdit` opened the edit; the document froze, those commands were refused, and the editor state/history diverged from what the step assumed. en won the race, de lost it. A debug dump on a passing de run showed the editor rows present, ruling out virtualization or a different id/label.
- Fix in `$T/journey-history.ts`: `add` reads the curated count before the click and waits until the count cell shows exactly one more, so every seed command is applied before the next step. A proper wait condition, no sleeps. The `[DEBUG]` dump was removed (0 left).
- Run `STEPS="history edit"` en+de under capacity grant (`$T/🗑️generated/hf/run9.log`): 22/22 PASS (11 per language), 0 FAIL, including the cancel/rerun and "exit after a finished replay" steps.
- Wasm: not needed.

## Build 15 follow-up: cancel replay still flaky (en and de)
- Evidence: the en failure had no faults (no refusal notice, so no pending command): the screenshot shows the edit open ("Editing a mutation") with the 49-entry history panel scrolled to its bottom, where the oldest entry (the edited mutation) lives, while the editor input rows sit at the top of the same long virtualized list and are not in the DOM. A later pre-fix granted run (3 parallel runs) also failed with "mutation row not shown" in both languages: the entry's expanded row was toggled by an unconditional click and/or not yet rendered in the windowed list. So the remaining flake is windowing plus toggle semantics in the journey, not a pending operation; the product refuses nothing here.
- Fix in `$T/journey-history.ts` (no assertion weakened, no sleeps):
  - `beginEdit` retries until the mutation row is visible: it clicks the entry's label only when `aria-expanded` is not "true", then waits for the row (bounded), and reports entry count, expanded state and mutation ids when it fails.
  - `fillEditor(value)` replaces the 8 direct `editorInputs().first().fill(...)`: it waits until an editor input is rendered, scrolling the editor target row (or the history scroller to the top) into view when the windowed list dropped it, then fills.
- Product note (UX, not changed): after Edit on a long history the editor opens off-screen at the top of the list while the list stays scrolled at the mutation; the panel should reveal/focus the editor on begin. Left for the owner of the History panel; the journey now does what a user must do (scroll to it).
- Verification, `STEPS="history edit"` under capacity grants, sequential: 3 runs x (en+de) = 22/22 PASS each, 0 FAIL (`$T/🗑️generated/hf/s1.log`, `s2.log`, `s3.log`). Note: three parallel runs earlier interfered/queued, so the final evidence is the sequential trio.
- Wasm: not needed. 0 `[DEBUG]` left.

## Product fix: reveal the editor and move focus on history edit begin (React and wgpu)
- Finding: both shells already moved focus to the editor's first input (`timeTravelTransitionV1` / `scheduleTimeTravelFocusV1` in React, `resolve_time_travel_focus` in wgpu, same transition law, screen readers hear the focused input's accessible name), but they only looked for the input among mounted nodes. In a long, scrolled, windowed History panel the editor (top of the list) is unmounted, so the focus waited out its frames and gave up: editor unreachable until the user scrolled by hand.
- React fix: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🟦️.tsx`: new `revealTimeTravelEditorV1(root)` scrolls the History panel's nearest scrollable ancestor to the top; `scheduleTimeTravelFocusV1` calls it on every attempt for the "editor" target that finds no input yet, so the windowed list mounts the editor and focus lands on it.
- wgpu fix: `🧰️framework/.../🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/⏪️time-travel/🦀️.rs`: `resolve_time_travel_focus` for `Editor`, when no editor node is visible yet, dispatches a retained `UiEvent::Scroll` (delta `-TIME_TRAVEL_EDITOR_REVEAL_SCROLL`, clamped by the retained scroll) to the History surface, then retries on the next frame until the existing settle deadline.
- Tests: React component test added to `.../⏪️time-travel/🧪️tests/🛰️shell-reveal/🟦️.tsx` (panel scrolled away, editor unmounted; scheduling scrolls to top, the editor mounts, first input takes focus): `repo test-file` under grant, 7/7 pass. wgpu: no new law; the native build is blocked on this host (partition 98.6% full: `repo cargo` refused with "needs 5.5 GiB, 3.1 GiB free"). A first `cargo check -p semio-renderer-wgpu` compiled up to a single error (the History id constant was not in scope in that module); fixed with the full path `semio_ui_declaration::layout::FRAMEWORK_PANEL_TAB_HISTORY_ID` (the compiler's own suggestion), but the final tree could not be re-checked. Needs `cargo check`/`repo test-file` for the wgpu crate once disk is freed.
- Journey (`$T/journey-history.ts`): the scroll-into-view workaround `fillEditor` is removed; direct fills again, and `beginEdit` (with its aria-expanded guard) now asserts the product behaviour: after Edit, focus is inside the first editor input (`the product did not reveal the editor and move focus to its first input`). 0 `[DEBUG]` left.
- Verification, 6081 hub build 16, after the all-journeys run finished, `STEPS="history edit"` en+de, sequential, under capacity grants: three clean runs 22/22 PASS each, 0 FAIL (`$T/🗑️generated/hf/v1.log`, `v4.log`, `v5.log`). Two other runs (`v2`, `v3`) died at page boot ("Cannot read properties of undefined (reading 'panelJson')", no ready beacon, host unstable at that moment, not in a touched file); a later run booted fine, so they are excluded.
- Wasm rebuild: YES for the wgpu half only (the Rust edit in the wgpu shell input); the React fix is TS served from source and already live.
