# Raster Inspector Test Failures (2026-12-15)

Crate: `semio-s-artifact-raster-raster-editor-panels` (`...✏️editor/📌️panels/`, tests in `🔍️inspection/🧪️tests/🎛️selection/🦀️.rs`).

Root cause for all three: commit `96fec9c850d` (and `c7d39e7de94`) moved the inspector to staged indirections and added image-grid controls. The code is correct and deliberate. The shared fixtures and test assertions still described the earlier contract. The crate split (clipboard, store-preparation, action-bridge, session) is not involved.

## 1. `inspector_stages_every_filter_with_its_authoritative_amount_bounds`

Verdict: stale test, code correct.

- The inspector stages `applyFilter` with `filter = "currentFilterConfiguration"`, `amount = 0`. The chosen kind and amount live in the session config (`setFilterKind` / `setFilterAmount`).
- Resolution at execution time: `commands/🌈️apply-filter` `resolve_configured_filter` copies `config.filter_kind` and `config.filter_amount` into the payload. It runs in `apply_filter_leaf` and in the pixel-edit producer stage 0 (`🖼️pixel-edit`), before any leaf is built. The action bridge (`🔁️action-bridge`) only decodes `applyFilter` into `RasterCommand::ApplyFilter` and drops no argument.
- End-to-end coverage already exists in the commands crate: `configured_filter_uses_the_committed_kind_and_amount` (setFilterKind, setFilterAmount, apply, leaf has brightness and 0.25). The panels crate cannot depend on the editor crate (cycle), so it cannot repeat that.
- Fix (test only): the apply row must stage `currentFilterConfiguration` with amount 0, and the filter-kind select must carry the configured kind as its value (`component.value == row.filter`), which is what makes the indirection resolve to the user's choice.

## 2. `inspector_pixel_actions_match_the_neutral_semantic_contract`

Verdict: stale fixture, code correct. Not a bug: a width of 0 never reaches the document.

- Path: inspector row `resize-pixels` / `crop-pixels` stages `transformImage` with `operation = resizeFromGrid | cropFromGrid` and zero extent. The four `image-grid-*` inputs and the bilinear toggle dispatch `setImageGrid`, which stores the user's width, height, x, y and bilinear in `config.image_grid` (`commands/📐️set-image-grid`).
- At execution `transform_image::resolve_configured_grid` (called by `transform_image_leaf` and by pixel-edit stage 0 on the admitted config snapshot) replaces operation (`resize` or `crop`), x, y, width, height and bilinear with the grid values before the leaf is validated and applied. `transform-image/🧬️schema` lists `resizeFromGrid` and `cropFromGrid` as valid operations.
- Existing end-to-end test `transform-image/🧪️tests` (fixture `configured-grid.json`): commits width 320 and height 192, dispatches `resizeFromGrid` with 0x0, asserts the leaf is `resize` 320x192, applies it, compares the pixels against the `image` crate's resize, and checks the inverse restores the document.
- The old fixture expected `resize`/`crop` with 512, which is just the grid default (`ImageGrid::default`) and was the pre-indirection contract.
- Fix (fixture only): `operations.json` now expects `resizeFromGrid` / `cropFromGrid` with width 0 and height 0.

## 3. `inspector_projects_selected_properties_and_foreground_in_both_languages`

Verdict: stale fixture, code correct. The 5 extra rows are intended, not duplicates.

Single unpixel-layer operations list has 22 rows, all with unique keys:
fill-selection, select-all, select-none, select-invert, mask-from-selection (5); invert, grayscale, clear, flip-horizontal, flip-vertical (10); rotate-clockwise, rotate-counterclockwise, crop-to-selection (13); filter-kind, apply-filter (15, filter-amount only for kinds with a range); resize and crop grid: image-grid-width, -height, -x, -y (19), image-grid-bilinear (20); resize-pixels, crop-pixels (22).

The 5 new rows are the `image-grid-width`, `-height`, `-x`, `-y` and `-bilinear` inputs. Without them a resize or crop could not carry the user's size, so they are required by the contract above. 22 is within `UI_FIXED_LIST_ITEMS` (32).

Fix (fixture only): `singlePixelSections.unmasked.operations` and `.masked.operations` changed from 17 to 22.

## Files changed

- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🎛️selection/🦀️.rs` (filter assertions)
- `.../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/operations.json` (resizeFromGrid, cropFromGrid, 0x0)
- `.../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/🔣️.json` (operations 17 to 22)

No production code changed.

## Result


The edits are applied, but the 21-test run could not be completed: no run of the panels crate has reached compilation of the raster crates since the edits.

Blockers, in order (logs in `🗑️generated/inspector-panels-test-{1..25}.log`):
- Runs 1 and 2: capacity ledger wait past 300 s behind two other cargo jobs, then the cache volume had 0.6 GiB free of 8 GiB needed (exit 75).
- Run 3: `No space left on device` while compiling `semio-s-artifact-stdio-bmp-mutations`.
- Run 4: compile error in `semio-os-store-one-item-publication` (`widened_demand` missing), from another agent's concurrent edit.
- Runs 5 to 25: the `actor-typegen` generated-source producer fails with `Cannot find module '../../🧗️ladder/🟦️.ts'` (earlier `💿️image-detach`) under `🧰️framework/.../native-build/💾️storage/🍎️image`. Another agent is reorganising that tree (many modified files there). It is outside this ticket and was not touched.

To finish: once that tree is consistent, rerun the command from the task. `raster-panels-test-retry.sh` in this folder loops it. Expected outcome: the three tests pass, since the assertions now match the code paths traced above.
