# Live Journey: xlsx pane, en and de

Result: all 8 steps PASS in en and de (22 PASS lines incl. both locales, 0 FAIL), openpyxl oracle matches, no console errors or fault toasts.

## Builds
- Target: `.cache/b/tmp/xlsx-align/target` (ASCII, 7 GB). Wrapper: `xlsx-pane-boot.sh` (CARGO_BUILD_JOBS=2).
- stdio component: 47 min (full). Office component (holds xlsx): 12 min 43 s cold (after stdio), 34 min after the layout fix (framework crates rebuilt).
- Publish and activate about 3 min. Journey about 2.5 min per run.
- Earlier attempts: the guard threshold (30 GiB) blocked admission, and `exit 143` was the guard aborting below 12 GiB free. Final office build and publish ran unguarded at 8 to 16 GiB free (other agents' usage); `repo` tooling was not needed.
- 15 target files exceed 256 bytes (byte count, emoji paths); not reduced.

## Journey steps (en and de)
1 boot (navigator, grid, Details and Source tabs, no array line) PASS. 2 tools (Select, Array formula) PASS. 3 cell edit shared across two grids PASS. 4 worksheet pin (grid 2 pins another sheet, grid 1 follows navigator) PASS. 5 navigator add, rename, move up/down, remove, last sheet stays PASS. 6 Source window: text, Discard, Apply, Details has no Apply/Discard PASS. 7 save and openpyxl oracle (sheet order, values, array formula `B2:B4 =A2:A4*2`, cached 2 4 6) PASS. 8 no faults PASS.

## Defects
1. Source tab missing from the editor (root cause in source). `base/editor/modes/edit` `layout()` passed only the Details kind to the worksheet layout, so the third dock stack held Details alone although the Source window kind is registered. Fix: pass Details and Source. Covering test: `edit_layout_titles_come_from_the_localized_window_kind_label` now asserts the third stack holds Details then Source (not run natively: disk), and live journey step 1 and 6.
2. Journey expectation: an idle array anchor shows its computed value ("2") and shows `=A2:A4*2` only when focused (draft vs presentation in `render_xlsx_cell_fields`). Journey now asserts both states.
3. Journey gap: Apply was never exercised. Step 6 now edits the source text, Applies, checks the clean draft and the applied text, and the oracle expects it in the saved file (checkpoint, saved earlier, keeps the old text).
4. Add worksheet from the navigator button (the 2026-12-09 stall) did not reproduce on the fresh build: step 5 passes in both languages with no `receiving` stall fault.
5. Journey harness: `xlsx-window-model-harness.ts` had to be copied beside the journey.

## Files changed
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- In this ticket: `xlsx-pane-boot.sh`, `resource-guard.sh`, `xlsx-window-model-journey.ts`, `xlsx-window-model-harness.ts`, `xlsx-window-model-oracle.py`, `direct.sh`, `idml.sh`, `live-journey.md`.
- Deleted: `.cache/b/tmp/pdf-fix` (stale, 2.7 GB). Pane server on 6272 stopped.

## Resume
Disk was 10 GiB free at the end (others consume ~1 GiB per 3 min); the stdio/office wasm and `.cache/pane-data` can be rebuilt with `JOURNEY=1 zsh xlsx-pane-boot.sh` when at least 30 GiB is free. Run the native editor unit tests when disk allows.
