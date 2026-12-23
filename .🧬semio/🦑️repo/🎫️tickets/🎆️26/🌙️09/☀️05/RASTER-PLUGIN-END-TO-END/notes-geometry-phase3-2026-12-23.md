# Transforms, canvas geometry and alignment aids (raster-geometry)

## State (2026-12-23, 02:20, frozen for the build round)

Code is written for every item. `raster-model`, `raster-diff` and `raster-mutations` passed `check --all-targets` (before later edits by other sessions). Not compiled: geometry and view-aid command crates, editor, panels, io, surface paint, wgpu renderer crates, pixels resample and compositing. No Rust test has run. Nothing was tried in a browser.

TypeScript: 50 files, 548 pass under `bun test`; its 3 failures need vitest features. Under the repo runner, `selection-focus` (83) and `navigator-camera` (11) pass. `Paint2dHost/🔤️text-editor/🧪️tests/⌨️tool-keys` cannot run there: it is not in any include glob of the project's Vitest config (owner of the text editor test).

Detail notes: `notes-document-phase3-2026-12-23.md`, `notes-geometry-commands-2026-12-23.md`, `notes-transform-gestures-2026-12-22.md`, `notes-view-aids-phase3-2026-12-23.md`, `notes-transform-size-wiring-phase3-2026-12-23.md`.

## Gaps for the next edit phase (read-only review)

- wgpu host: free transform and crop have no visible Apply or Cancel, and no flip control (Enter, Escape, `h`, `v` only). A mouse-only user cannot commit a free transform.
- Inspector transform fields: X, Y, scale X and Y, rotation, horizontal shear. Missing: vertical skew, pivot, constrain toggle, and their EN/DE labels.
- React host flip buttons: added (`Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`), not tried in a browser.
- `crop-canvas` and `nudge-layer` are covered only by the geometry command round-trips; no TypeScript or `sharp` test of their own.
- View-aid switches are editor config, so they are not undoable (deliberate: view preferences, not document content).

## Still open

- Compile and run all Rust tests; `update --offline` for the new crates in the raster `Cargo.lock`.
- Undo of a selection transform restores pixels but not the moved selection (the selection is editor config, outside document history). Needs a framework way to undo a command's config edit with its document edit.
- Not built: mutations `transform-selection` and `resize-document` (the commands emit existing mutations in one edit, so concurrent replay follows those); `transform-image` still has `bilinear` instead of a filter; job previews are stage labels only; a mask selection previews only its outline.
- A visible adjustment or mask-blend layer cannot be a clipping base.
- Over-limit test crate reported by the model work: `raster-tests` (raster-build moved test modules since; re-measure).

## Check in the browser (each in English and German, then undo and redo)

1. Tools appear with labels and keys: Move (`q`), Free Transform (`shift+t`), Crop (`c`).
2. Move: drag a layer; drag selected pixels; arrows move 1 px, Shift 10 px.
3. Free transform on a layer and on selected pixels: 8 scale handles, rotation outside corners, Ctrl-drag edge skews, pivot presets, Shift constrains and snaps to 15 degrees, `h` `v` flip (React also has two flip buttons), `,` `.` rotate, Tab cycles handles, Enter applies one history step, Escape cancels. Check Tab and Escape in the wgpu host too, including Escape right after a selection drag.
4. Numeric transform fields in the inspector.
5. Canvas frame visible, outside dimmed. Canvas Size with each anchor and constrain. Image Size with each filter; progress, cancel commits nothing; guides scale with it.
6. Crop tool starts at the canvas; handles; Enter commits, Escape cancels.
7. Clipping toggle: composite, export, layer tree marker, undo. A masked pixel layer's inspector renders in both paint targets.
8. View section (nothing selected): rulers, grid, guides, snapping switch on and off; drag from a ruler makes a guide, dragging it back removes it; numeric guide entry; snapping while moving, scaling, cropping.
9. Selection: colour range, grow, shrink, feather, border with the radius field.

## Surface paint admission split (2026-12-23, not compiled)

`semio-framework-surface-paint` active lines, measured with `readRustSourceClosureV1`: host 4367 -> 3545, wasm32 4636 -> 3814 (limit 4000).

New crates in the `🧰️framework` workspace, sources not moved (`lib.path = "../../🦀️.rs"`), TS twins unchanged, `P` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`:

| crate (`semio-framework-surface-paint-…`) | folder | lines |
|---|---|---|
| `transform-gesture` | `P/🔄️transform-gesture` | 398 |
| `snapping` | `P/🧲️snapping` | 127 |
| `rulers` (depends on snapping) | `P/📏️rulers` | 105 |
| `pixel-keys` (new: pure part of `⌨️keyboard`) | `P/🎹️pixel-keys` | 199 |

- Each has `📦️packages/🦀️rust/{Cargo.toml,📋️project.json}`. Public API of surface-paint is kept by explicit re-exports in `P/🦀️.rs`; `transform_gesture` is now a crate re-export.
- Changed: `P/🦀️.rs`, `P/⌨️keyboard/🦀️.rs`, `P/📏️rulers/🦀️.rs`, `P/📦️packages/🦀️rust/Cargo.toml`, `🧰️framework/Cargo.toml` (members), `📋️build-owners.json`, `🗺️surface/📦️packages/🦀️rust/📜️script.ts` (`SURFACE_PACKAGES`).
- Tests: view-aid test now mounted by the rulers crate; the pure keyboard fixture test moved from `P/🧪️tests/🔬️unit/🦀️.rs` to `P/🧪️tests/🔬️unit/🎹️pixel-keys/🦀️.rs` (pixel-keys crate). Fixtures did not move.
- `🧭️view-aids` stays: it is `impl RasterHost`.
- Still to do: offline lock update of `/Cargo.lock` and `🧰️framework/Cargo.lock`; compile and test.
- Open: mounting `🕹️navigation-tool` (`notes-picking-zoom-phase3`) adds about 200 lines: host stays near 3750, wasm32 would be about 4000, so check wasm32 then.
