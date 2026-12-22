# Raster image editor plugin: reliability and test coverage audit (2026-12-22)

Read-only audit. No builds, tests, servers or modifying git commands were run. No source was edited.

## Scope and conventions

- Plugin root: `✏️s/🔌️plugins/🖨️raster`. Main code: `SUB` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.
- Hub manifest: `HUB` = `🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json` (repo root).
- Paths below are relative to `SUB` unless they start with `✏️s/`, `🌎️hub/` or `🧰️framework/`.
- Production code was taken as the Rust files before the first `#[cfg(test)]` marker (254 non-test `.rs` files under `SUB`). Test files were identified by path (`🧪️tests`, `🧫️fixtures`, `🔬️unit`, `.test.ts`, `.feature`).
- Panic-prone sites were counted by grep (`unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`). About 261 production hits remain. Only a sample was traced to its guard. The guard verdicts below are not an exhaustive proof.
- Status labels: **Confirmed** means read directly in source. **Suspected** means source suggests it but runtime behaviour was not checked.

## Findings, ranked by user impact

### F1. Raw internal error codes are shown to users for most raster refusals (Confirmed)

- Trigger, two examples: changing a property of a locked layer (`SUB/✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs:110` returns `raster-layer-locked`), or exporting a document with every layer hidden (`SUB/✏️editor/📤️export/🧵️work/🦀️.rs:94` returns `raster.export-no-visible-pixels`).
- Cause: `HUB` declares only 19 `faultNotices` (`manifest.apps[0].faultNotices`). A grep of production Rust for raster-prefixed string literals found about 245 candidate codes, of which about 226 have no declared notice. The framework falls back to `UNDECLARED_FAULT_NOTICE_V1`, "The operation was refused ({code}).", in `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts`.
- Consequence: the user sees an English or German sentence with an internal code such as `raster-layer-locked`, with no hint about what to change.
- The existing framework fault-notice test (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/📢️fault-notices/🟦️.ts`, around line 417) validates notices that are published. I found no check that every raised code is declared.

### F2. Asset pool cap of 64 live images refuses further image writes, with a declared notice that is never raised and an English-only cause (Confirmed)

- Limit: `SUB/🧬️schema/🗺️owned-map/🦀️.rs:3` sets `RASTER_OWNED_MAP_CAPACITY = 64`.
- Refusal: `SUB/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:219-221` returns `fatal("mutation.apply.capacity", "The asset pool already holds {n} images.")` when a new image key would exceed 64. `SUB/🧬️schema/🔺️diff/🌲️layer-tree-apply/🦀️.rs:498` has a second capacity refusal.
- Trigger: a document with 64 distinct live images. Each imported PNG and each layer holding its own pixels or mask holds one image. Replaced images are released (`repaint-canvas/🦀️.rs` `released`), so repeated strokes on one layer do not count against the cap.
- Consequence: painting, filtering, masking or importing is refused. The user sees "The operation was refused (mutation.apply.capacity): The asset pool already holds 64 images.", with the cause in English even in German. The declared notice `raster.document.too-large` ("The image has too many layers and assets for this action.", `SUB/✏️editor/🎮️commands/🖌️paint-stroke/🦀️.rs:82`) is the only place that code string appears, so it is never shown.

### F3. Long streamed strokes are silently truncated at 2,048 points and committed short (Confirmed in source; practical frequency Suspected)

- Code: `SUB/✏️editor/🎮️commands/🖌️paint-stroke/🦀️.rs:170-180` (`extended`) stops appending once a stroke holds `RASTER_STROKE_MAXIMUM_POINTS` (2,048) points, with no error.
- Commit path: `continue_stream` (line 204) and `finish_stream` (line 211) call `extended` and then `ToolYield::Commit`. A streamed stroke therefore commits the truncated version.
- Trigger: one press-and-drag gesture with more than 2,048 distinct samples. At 120 Hz that is about 17 seconds of continuous movement.
- Consequence: the committed stroke ends early, so the pixels do not match what the user drew. No notice is shown.
- Tests: the retained-work path has overflow tests (`SUB/✏️editor/🎮️commands/🖌️paint-stroke/🧵️work/🧪️tests/🦀️.rs:37-45`). I found no test that streams past the cap through `continue_stream`/`finish_stream`.

### F4. PNG import refuses files over 3,070,976 bytes and the message does not state the limit (Confirmed)

- Limit: `SUB/✏️editor/🎮️commands/📥️import-png/🦀️.rs:7` sets `MAX_FILE_BYTES = 3*1024*1024 - 1024`. `base64_offset` (lines 12-19) refuses anything larger.
- Notice: `HUB` `raster.import.png-file` reads "Choose a PNG within the import size limit." (EN) and the German equivalent. The number is not given.
- Trigger: choose a PNG of 3 MB or more, for example a photo exported as PNG.
- Consequence: the file is refused and the user cannot tell the limit from the message. Whether the shell picker enforces `max_file_bytes` before reading the file was not verified.

### F5. Pasted or copied PNG content is capped at about 1.2 MB (Confirmed for the limit; user text Suspected)

- Framework constants: `🧰️framework/🔨️modules/🎠️kernel/📋️clipboard/🦀️.rs:4-6` give text max 1,048,576 bytes, metadata 16,384 bytes, fragment 1,048,576 × 6 + 16,384.
- Derived limit: `SUB/✏️editor/📋️clipboard/🖼️system-png/🦀️.rs:5` sets `CLIPBOARD_PNG_MAX_BYTES = (fragment − metadata) / 5 = 1,258,291` bytes. The paste path (`📌️paste/🦀️.rs:20`) uses the smaller of this and a mounted-owner ceiling.
- Trigger: paste a screenshot or other large PNG from another app, or copy a large selection whose PNG encoding exceeds about 1.2 MB.
- Consequence: the paste or copy is refused. The exact text was not traced; it is probably a generic refusal or the framework's `clipboard.paste.incompatible` / `clipboard.copy.failed` notice.

### F6. Layers without a stored extent default to 512 × 512 (Suspected)

- Code: `SUB/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:60` uses `width.unwrap_or(512)` and `height.unwrap_or(512)`. `SUB/✏️editor/📋️clipboard/🖼️source/🦀️.rs:35-36` does the same for clipboard source.
- Trigger: a pixel layer whose stored width or height is missing but whose image has another size. I did not establish that such layers can exist after import or load.
- Consequence if reachable: paint, fill or clipboard operations use the wrong grid, so pixels land in the wrong place.

### F7. Panic surface in retained-work state machines (Suspected)

- Around 260 production `unwrap`/`expect` sites. Examples: `SUB/✏️editor/📤️export/🧵️work/🦀️.rs` (`self.data.as_ref().unwrap()`, `self.composite`/`self.png` unwraps across stages, lines 16 and around 40-100); `SUB/✏️editor/🎮️commands/🖼️pixel-edit/🦀️.rs` (`self.owned.as_mut().unwrap()` in each stage); `SUB/✏️editor/📋️clipboard/✂️copy/🦀️.rs` (`expect("clipboard owned state is present")` in many stages).
- Guards verified: `move-layer/🦀️.rs:29,34` and `patch-layer/🦀️.rs:109` unwrap a lookup that was just proven by `find_layer` on the same id, so they are not findings. `mask-from-selection/🦀️.rs:30-31` and `select-pixels/🦀️.rs:71,93` `unreachable!` calls follow a shape check on the same value, so they are not findings. `reserved-import/🦀️.rs:52-53` is guarded by `is_some()`, and line 83 checks before the `take().unwrap()` at line 87.
- Trigger: a cancel or fault that retires a stage field before a later stage reads it. I did not construct one.
- Consequence if reachable: a panic inside the editor job. I did not determine whether the host isolates it.

### F8. Archive snapshot transform steps have no cancellation hook (Suspected)

- Files with work functions and zero `is_cancelled`/`cancel`/`begin_close` references: `SUB/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🦀️.rs` (4 work functions), `.../🪄️paged-transform/🧬️structure/🦀️.rs`, `.../🪄️paged-transform/🖼️assets/🦀️.rs`, `SUB/🚪️io/💾️binary/📸️snapshot/🛬️paged/🦀️.rs` (4 work functions), `SUB/🚪️io/💾️binary/🧬️mutations/selection.rs`.
- Trigger: open or save a large `.semio` document.
- Consequence: a long non-interruptible step, which can freeze the UI. Cancellation may be handled by the caller; not verified.

### F9. Canvas side up to 16,384 px with no visible total memory cap in the plugin (Suspected)

- Limits: `SUB/🧬️schema/🧬️mutations/🔄️transform-image/🦀️.rs:22` sets `RASTER_IMAGE_MAXIMUM_SIDE = 16_384`. The patch path accepts width and height from 1 to 16,384 (`raster_patch_layer_operations` in `SUB/✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs`).
- A 16,384 × 16,384 RGBA8 image is 1 GiB. The pixel budget (`validate_extent`) that should bound this was not found in the plugin tree.
- Trigger: set width and height to 16,384 by patch or transform.
- Consequence: allocation failure, out-of-memory or a very slow render, with no specific notice.

### F10. English-only cause text in fault paths (Confirmed for the examples)

- Examples: `repaint-canvas/🦀️.rs:220` and `layer-tree-apply/🦀️.rs:498` build English messages with `format!`. The framework shows them as the cause in `UNDECLARED_FAULT_CAUSE_NOTICE_V1` (`notice-labels/🟦️.ts`), so German users see English text.
- I did not count every such message.

## Reviewed and not counted

- Image-size slices in `repaint-canvas/🦀️.rs:197-209` (`painted_region`) are guarded by bounds and sample-length checks.
- `mask-from-selection/🦀️.rs` `from_original_action_value` `unreachable!` calls are guarded by the 2–3 field and key checks above them.
- `select-pixels/🦀️.rs` `unreachable!` calls are guarded by `validate_fields`/`validate_original_value`.
- `io/📝️text/🧬️mutations/image.rs:44` `unreachable!` is preceded by a `matches!` check that returns an error.
- `asset-content-and-patch` `NEXT.try_update(...).expect(...)` is a global `u64` counter and is not reachable in practice.
- `export/🟦️.ts:3` `raster.export-page-limit` (3,072 bytes per page) is an internal chunk bound.

## Test coverage table

Legend. Fixture: a language-neutral JSON fixture under a test or fixtures folder, with the count of matching files. 3P oracle: a third-party oracle (`sharp`, `ajv`, `node:zlib`) in a test for this command. Python: the stdlib-only Python reference `SUB/🧪️tests/🖨️mutate-raster-1/🐍️.py`, which covers the mutation kinds named in its handlers; per-row inclusion was not verified. Undo: test files that mention undo, inverse or redo for this command. Browser: no repo-committed browser workflow for raster exists in the scan. Browser workflow scripts appear only under the ticket folder (`raster-browser-workflow.ts`, `raster-archive-workflow.ts`, `raster-layer-stack.ts`). I did not verify whether any runner globs them.

Counts are keyword-based, so treat them as approximate.

### Editor commands (`SUB/✏️editor/🎮️commands`)

| Command | Fixture | 3P oracle | Undo | Browser | Verdict |
|---|---|---|---|---|---|
| add-layer | 7 | none (Python) | 7 | none | fixture + undo |
| apply-filter | 44 | none at command level | 6 | none | fixture + undo, 3P missing |
| set-filter-kind | 0 | none | 0 | none | unit only |
| set-fill-tolerance | 1 | none | 1 | none | thin |
| set-brush-opacity | 0 | none | 2 | none | unit + undo |
| set-filter-amount | 0 | none | 0 | none | unit only |
| set-brush-color | 0 | none | 1 | none | unit only |
| set-active-example | 2 | none | 1 | none | fixture + undo |
| mask-from-selection | 3 | yes (`mask-selection-oracle`, sharp) | 2 | none | strongest |
| set-mask-value | 0 | none | 0 | none | unit only |
| set-paint-target | 0 | none | 0 | none | unit only |
| recenter-composite | 0 | none | 1 | none | unit + undo |
| select-pixels | 3 | none | 0 | none | fixture, no undo |
| set-selection-merge | 0 | none | 1 | none | unit + undo |
| toggle-layer-visible | 1 | none | 0 | none | fixture, no undo |
| set-layer-visible | 1 | none | 0 | none | fixture, no undo |
| duplicate-layer | 3 | none | 1 | none | fixture + undo |
| set-brush-size | 0 | none | 1 | none | unit + undo |
| set-image-grid | 1 | none | 1 | none | fixture + undo |
| export-png | 3 | yes (sharp round-trip, ajv schema) | 0 | none | export, no undo (expected) |
| drop-layer-kind | 1 | none | 0 | none | fixture, no undo |
| import-png | 1 | via `reserved-import/🧪️structured-wire/image-oracle.ts` (zlib) | 0 | none | no undo test |
| camera | 0 | none | 3 | none | unit + undo |
| transform-image | 44 | none at command level | 7 | none | fixture + undo |
| paint-stroke | 33 | none at command level | 6 | none | fixture + undo; stream past 2,048 untested |
| set-brush-hardness | 0 | none | 1 | none | unit + undo |
| set-composite-viewport | 0 | none | 0 | none | unit only |
| pixel-edit | 1 | none | 0 | none | no undo test |
| delete-layer | 8 | Python | 6 | none | fixture + undo |
| move-layer | 8 | Python | 6 | none | fixture + undo |
| flatten-layers | 4 | yes (sharp) | 3 | none | fixture + undo + 3P |
| work-app | 0 | none | 0 | none | no tests found |
| patch-layers | 2 | none | 1 | none | fixture + undo |
| patch-layer | 1 | none | 2 | none | undo present, thin fixtures |
| commands-2 | 0 | none | 0 | none | no tests found (registration module) |
| fill-region | 43 | none at command level | 6 | none | fixture + undo |
| fill-selection | 39 | none at command level | 6 | none | fixture + undo |
| merge-down | 3 | yes (sharp + ajv) | 1 | none | fixture + undo + 3P |

### Document mutations (`SUB/🧬️schema/🧬️mutations`)

| Mutation | Fixture | 3P oracle | Undo | Browser | Verdict |
|---|---|---|---|---|---|
| move-layer | 8 | Python | 6 | none | covered |
| rename-layer | 6 | Python | 6 | none | covered |
| apply-filter | 44 | sharp at pixel-mutation level | 6 | none | covered |
| codec-bridge | 0 | none | 0 | none | **no tests found** |
| change-layer-opacity | 6 | Python | 7 | none | covered |
| create-layer | 5 | Python | 6 | none | covered |
| change-layer-adjustment-kind | 5 | Python | 4 | none | covered |
| change-layer-adjustment-parameter | 5 | Python | 5 | none | covered |
| change-layer-blend-mode | 6 | Python | 5 | none | covered |
| change-layer-pixels | 5 | Python | 5 | none | covered |
| change-layer-mask | 1 | sharp (`🧬️schema/🧪️tests/🎭️mask`) | 5 | none | covered |
| targets | 0 | none | 2 | none | TS tests only |
| layer-properties | 0 | none | 0 | none | **no tests found** |
| change-layer-visible | 6 | Python | 6 | none | covered |
| resize-layer | 6 | Python | 6 | none | covered |
| change-layer-transform | 1 | Python | 6 | none | covered, thin fixtures |
| reorder-layers | 6 | Python | 7 | none | covered |
| transform-image | 44 | sharp | 7 | none | covered |
| change-layer-locked | 6 | Python | 5 | none | covered |
| write-pixel-region | 1 | sharp (`🔲️pixel-mutations`) | 6 | none | covered, thin fixtures |
| add-layer-asset | 5 | Python | 7 | none | covered |
| paint-stroke | 33 | sharp via pixels suite | 6 | none | covered; stream cap untested |
| pixels | 37 | sharp (24 oracle hits) | 27 | none | strongest |
| layers | 168 | Python + sharp | 44 | none | strongest |
| remove-layer-asset | 4 | Python | 5 | none | covered |
| delete-layer | 8 | Python | 6 | none | covered |
| fill-region | 43 | none at mutation level | 6 | none | fixture + undo |
| fill-selection | 39 | none at mutation level | 6 | none | fixture + undo |

Browser column: no mutation or command has a repo-committed browser workflow. The language-neutral cross-implementation case is `SUB/🧪️tests/🖨️mutate-raster-1/🥒️.feature` (Rust against a stdlib-only Python reference), which is not a browser test.

## Ranked fix list

1. **F1, F2, F10: declared, localized notices for every user-reachable raster code, and a coverage check.** Files: `HUB` (`manifest.apps[0].faultNotices`), the generator that emits it, `🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts`, the framework fault-notice test under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧬️schema/📋️orchestration/📢️fault-notices/`, and the `format!` messages in `SUB/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs` and `layer-tree-apply/🦀️.rs`. Add a test that fails when a raised raster code has no notice.
2. **F3: stream truncation.** Replace the silent `break` in `extended` (`SUB/✏️editor/🎮️commands/🖌️paint-stroke/🦀️.rs:170-180`) with the overflow carry the retained path already uses, or refuse with a notice. Add a stream test past 2,048 points through `continue_stream`/`finish_stream`.
3. **F2: asset cap.** Emit the declared `raster.document.too-large` notice from `repaint-canvas/🦀️.rs:219-221` and `layer-tree-apply/🦀️.rs:498`, state the cap, and add a boundary test at 64 images.
4. **F4: PNG import limit.** Put the number (3 MB) in the notice text, in EN and DE. Files: `SUB/✏️editor/🎮️commands/📥️import-png/🦀️.rs`, `HUB`. Consider streaming import for larger files.
5. **F5: clipboard PNG ceiling.** Raise it or chunk it, and add a user notice. Files: `SUB/✏️editor/📋️clipboard/🖼️system-png/🦀️.rs`, `📌️paste/🦀️.rs`, `🧰️framework/🔨️modules/🎠️kernel/📋️clipboard/🦀️.rs`.
6. **F9: canvas memory budget.** Locate `validate_extent`, set a total pixel budget, and refuse with a declared notice. Files: `SUB/🧬️schema/🧬️mutations/🔄️transform-image/🦀️.rs`, `SUB/✏️editor/🎮️commands/🩹️patch-layer/🦀️.rs`.
7. **F6: remove the 512 default.** Make stored width and height mandatory for pixel layers. Files: `SUB/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:60`, `SUB/✏️editor/📋️clipboard/🖼️source/🦀️.rs:35-36`.
8. **F7: convert stage-owned `unwrap`s to explicit state errors.** Start with `SUB/✏️editor/📤️export/🧵️work/🦀️.rs`, `SUB/✏️editor/🎮️commands/🖼️pixel-edit/🦀️.rs`, `SUB/✏️editor/📋️clipboard/✂️copy/🦀️.rs`. Add cancel-during-stage tests.
9. **F8: cancellation for archive steps.** Add cancel hooks to `SUB/🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/` and `SUB/🚪️io/💾️binary/📸️snapshot/🛬️paged/`.
10. **Test gaps.** Add undo and fixture tests for `select-pixels`, `pixel-edit`, `import-png` (undo), `set-filter-kind`, `set-filter-amount`, `set-mask-value`, `set-paint-target`, `set-composite-viewport`. Add tests for `codec-bridge` and `layer-properties`, or delete them if they are dead. Add a repo-committed browser workflow for import, paint, undo and export; the current browser scripts are only in the ticket folder.

## Could not determine

- Whether a failed PNG decode or paste after partial base64 ingestion leaves a half-added layer. `reserved-import/🦀️.rs` captures failures and retires candidate and asset fields, and tests exist for denied close, but I did not trace the failure end to end.
- Whether each of the roughly 260 `unwrap`/`expect` sites is guarded. I verified only a sample (listed above).
- Whether the shell picker enforces `max_file_bytes` before import (F4).
- The exact text a user sees for clipboard refusals (F5) and for `raster-*` codes that the shell maps to an undeclared notice.
- The pixel budget (`validate_extent`) and any total memory cap (F9).
- Whether cancellation is handled above the archive steps (F8).
- Runtime behaviour of every claim marked Suspected. No tests or builds were run, as the rules required.
- Whether any repo runner globs the browser scripts in the ticket folder.
