# Block 2D and 5D board windows keep pan and zoom, 2026-12-28

Carried into the release copy `F` on 2026-12-29 (see the last section). Nothing in Rust was compiled. `B` = `✏️s/🔌️plugins/🧱️block`, `H` = the renderer's `🧱️elements/📐️Canvas2dHost`.

## Approach

A window config (as in Flow and Jack), one per window instance, not the editor config that 3D and 5D use for the World camera.

- The editor config is shared by all windows of a document, so two windows would overwrite each other. A window config cannot.
- It is local, has no document mutation and so no undo step, and the shell already stores window configs per document for view actions (`H/../💾️kept-view/🪟️window-configs`).
- One shared source (`B/🔨️modules/🪟️board-view`) with one record and one `set-view` mutation, mounted by both editors with `#[path]`. No new crate and no `Cargo.toml` change.

Block 5D's Plan window had the same gap: only its World window declared `setCamera`. It is fixed the same way.

## Behaviour

- The record is `{x, y, zoom, revision, fitted}`; `revision` is the framing revision of the drawing (node kind or part identity).
- Saved by the person for this drawing: the scene camera is the saved one and the framing is dropped, so a reload opens there.
- Zoom to fit (Shift+1 or the context menu, already English and German): saved as `fitted`; the framing stays, so the next opening fits at the then size.
- Another drawing (another node kind or part id, so an example or document switch): fitted, also when switching back; that fit replaces the kept view. Edits never refit: the 5D plan framing revision now hashes the part id only, no longer its shape and size.
- Host, opt-in through the meta value `keepsView`: the opening fit and re-announcements are not published, gestures are published once per burst (existing debounce), a fit carries `fitted: true`, and a kept fit never replaces the live fit. Other canvases behave as before.
- In 5D `setCamera` serves both windows: a camera with `x` is the plan view (window config), one with `position` the world camera (config). Lanes are `config` and `window-config`.
- The action is hidden from the palette, chrome audience, labelled in English and German.

## Files

- New: `B/🔨️modules/🪟️board-view/` (Rust, five schema files, fixture, TypeScript and Rust tests).
- 2D: editor `🦀️.rs`, new command `🎥️set-camera`, board window, editor unit test (20 to 21 routes), `🧬️schema/📸️snapshot/🦀️.rs` (`block2d_framing_revision` is now `pub`).
- 5D: editor `🦀️.rs`, `set-camera` command (`camera` and `board` are optional), board window, editor unit test (one constructor).
- `B/🧪️tests`: publication-authority fixture, and `window-config` added to the law's lane type.
- `H`: `🧾️meta`, `🗂️layers-session`, `🔶️scene`, new `🧪️tests/🪟️kept-view` with fixture.

## Tested

- `B/🔨️modules/🪟️board-view/🧪️tests/🟦️.ts` (ajv as oracle): 3 pass.
- `H` vitest: 420 pass, including the two new ones; the 6 files it cannot bundle (`bun:test`, `bun:sqlite`) run with `bun test` together with the 2D surface test: 24 pass.
- Publication-authority audit: green, `Block2dPlayApp:21, Block3dPlayApp:39, Block5dPlayApp:25; hostile=21`.
- Changed Rust parsed with `rustc -Z parse-crate-root-only`.

## Unverified until it compiles and runs

- Compilation, in particular the derives and config macros of the shared module inside the editor crates.
- All Rust tests, including `🪟️board-view/🧪️tests/🦀️.rs` and the editors' route, round-trip and declared-action laws.
- In the browser: the retained `setCamera` publication into the window config, restore after reload (needs stable window ids), and an empty publication being dropped by the host.
- TypeScript type check (not allowed during the build).
- The wgpu canvas host does not publish this view and was not changed.

## In the release copy `F`

Matches the 3D rule: kept on edits, fitted on first opening, on example or document switch and on fit view. The boards have no separate first-content case: the node kind or part outline is always drawn.

Added after the first round (live and `F`): refit on switching back (`shownKept` in `🗂️layers-session`, one more host test), 5D plan framing revision by part id, German "Block" in the 2D action description.

Edited files were patched hunk by hunk and are identical in live and `F`; the 12 new files are identical too. In `F`: publication-authority audit green (21, 39, 25), board-view and 2D surface tests 6 pass, changed Rust parses.

## Restore refused on guest D, fixed 2026-12-29 (live only; `F` patch waiting)

Saving worked; restore answered `Window owner must declare its original native Pack receiver`. The owner had no native restore path, and the first tests never loaded saved bytes.

Chain, checked by reading:

| Step | State |
| --- | --- |
| Save: view action, shell captures the packs | worked on D |
| Format: `s.block.block.boardwindow.config` Pack v1 and its history of `set-view` operations (Pack values) | unchanged |
| Restore order: the shell restores after the document load and before the refresh | ok |
| Admission: kind id and Pack at most 4096 bytes checked by the loader | ok |
| Native Pack receiver: record needs `DslReceiving` and `OriginalArtifactPackReceiving`; owner needs `native_pair_demands` and `admit_native_pair` | was missing, added |
| Operation replay: owner needs `native_operation_wire` with the Pack-value receiver (as Raster, which has the same field-set operations); the default wire would refuse next | added |
| Camera: `show` now applies only a finite camera with positive zoom and the matching drawing | hardened |
| First frame and opening fit: a chosen view drops the framing, so the host does not fit; covered by the host's `kept-view` tests | ok |

A setting that is damaged or of another vocabulary is refused and the shell ignores it. Settings written by guest D may be refused once and are overwritten by the next pan.

Tests (not compiled, not run): `a_saved_board_view_is_restored_into_its_window_only` in the 2D and 5D editor unit tests: the saved bytes go through `advance_window_config_load`; truncated, flipped, empty, document bytes and another window kind are refused and change nothing; a second board window keeps its own view.

Block 3D does not use this mechanism: its camera is in the editor config, and it declares only a window transient.

Patch for `F`: `board-view-restore.patch` in this folder (`patch -p1` from the `F` root; dry run applies cleanly).

Outside Block: window config owners without `admit_native_pair` have the same refusal (Flow, Jack, Writer, Sequence, Curation, Architect program, generation2d, wfc, norm). Not touched.

## Imported 5D plan view once not restored (found by reading, fixed in live and `F`)

Import path: the imported program is published and usable first; then the shell copies byte files and only then runs `keepImportedProgramV1`, whose identity step calls `keptWindowConfigsV1.restore`, and attaches the document after that. A pan or zoom in this gap has no document name yet, so it was held as "unnamed"; `restore` deleted that mark, dropped the pending capture and loaded any stored settings over the window. The view was never saved; the next pan saved normally.

Fix (`💾️kept-view/🪟️window-configs`): when the person set something before the document had its name, `restore` leaves those windows as they are, loads the other stored settings and saves the result under the document. A session row in the fixture forces the order; it fails on the old code and passes now (13/13).

Not proven to be the observed run (no log of it). The gap is as long as the byte-file copy and the first archive read, so normally short.

Remaining, not changed: a save is a chain (120 ms camera debounce, guest publication, pack read, IndexedDB write) with no `pagehide` flush, so a reload before it ends loses the last view. The journey reloads at least 4 s after the wheel, which is normally far longer than the chain.
