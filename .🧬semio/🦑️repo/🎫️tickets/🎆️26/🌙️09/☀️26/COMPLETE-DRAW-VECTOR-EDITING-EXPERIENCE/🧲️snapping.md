# 🧲️ Snapping in the draw editor

## Failures and gaps first

- **No check has run.** Rust is written, never compiled. All tests and the benchmark are written, not run.
  - Local `repo test-file` before the test hold ended with exit 75 before any test executed (run `20261222T161018617Z-47566-nyrfau`).
  - Three fleet calls were refused with `no-cut` (no live replica cut): runs `20261222T162205537Z-94021-rwzz0b`, `20261222T163215784Z-20987-c444w8`, `20261222T163924086Z-38909-t0rn6k`.
- **Large drawings are not shown at all, so snapping cannot reach them.** The scene preparation refuses more than 1 024 root layers (`prepare_source`) and more than 1 024 scene nodes or 65 536 segments (`DocumentSceneLimits`, `paint_limits`). The 16 384-node threshold could never be reached; it is gone. Raising these limits belongs to the scene pipeline.
- The benchmark therefore measures the index alone (one run per layer), not the canvas at 10 000 or 50 000 layers. Its cost per later event grows linearly with the number of runs; at 50 000 layers the runs would need merging.
- The first event of a gesture assembles the index from the scene job's runs: at most 1 024 nodes, without walking or sorting segments. A dragged path is the one exception: its own anchors (up to 65 536) are sorted in that event.
- Candidates of a changed root are missing between a new revision and its indexing; candidates of unchanged roots stay.
- The candidate runs are dropped in one step when their scene shell closes; they are not part of the retirement demands.
- `Mod+U`: by reading the web host (`ShellHost` calls `preventDefault` for a matching app key binding) the page source does not open; not tried in a browser. While a text field has focus the host leaves the key to the browser. No extra binding was added.
- Equal spacing looks at most at 64 nearest boxes per side and run, applies to moves only (not resize or drawing), and uses neighbours that overlap the moving bounds on the other axis.
- No Rust test drives the scene job until the candidates are complete through a mounted scene; the tests index a prepared scene directly.
- Gradient-handle drags and select, marquee, lasso, node-selection, trace and boolean presses do not snap.
- Without a mounted prepared scene there are only artboard candidates.

## What a user can do

- Move, resize, draw shapes, place pencil start and end points and pen anchors and drag path nodes with snapping to object edges and centres, artboard edges and centre, path anchors and, when enabled, the grid. Objects win over equal spacing, equal spacing over the grid, per axis.
- Moving between or beside objects snaps to equal gaps and shows both gaps.
- Rotate in 15° steps with Shift (already provided by the handle geometry; unchanged).
- Hold Ctrl or Cmd during a drag to suspend snapping. On a side transform handle the same modifier also turns the resize into a skew (see `🖊️pen-navigation.md`).
- Guide lines show during the gesture (ephemeral, local only).
- Toggle "Snap to Objects" / "An Objekten ausrichten" (default on, `Mod+U`) and "Snap to Grid" / "Am Raster ausrichten" (default off, `Mod+Shift+U`) in the canvas window options or the command palette. Both persist in the local window config.
- Hidden layers and the moving layers, including every layer of a moved group, are no candidates; locked visible layers are.

## Files

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `T` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands`.

- Geometry (new): `S/🧬️schema/🧮️geometry/🧲️snapping/` (`🧬️schema/🔣️.json`, `🦀️.rs`, `🟦️.ts`, `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`), fixture `S/🧪️tests/🧫️fixtures/🧮️geometry/🧲️snapping/🔣️.json` (20 cases; the TS test also cross-checks against d3-array on 10 000 boxes), module line in `S/🧬️schema/🧮️geometry/🦀️.rs`.
- Candidates (new): `S/🧬️schema/🎬️scene/🧵️mounted/🧲️candidates/🦀️.rs`; in `…/🧵️mounted/🦀️.rs` the scene job indexes them after publishing the picture (chunks of 1 024, yielding with the turn budget), keeps them for unchanged roots on a patch, and lends them through `with_candidates`. Text candidates are the prepared glyph bounds.
- Benchmark (new, ignored): `snapping_cost_for_1000_10000_and_50000_layers` in `S/🧬️schema/🧮️geometry/🧲️snapping/🧪️tests/🔬️unit/🦀️.rs` (`#[ignore = "release benchmark"]`; `repo bench` covers build objectives, not code timings).
- Wiring: `T/🖱️canvas-pointer-down/🧲️snapping/🦀️.rs` (new), `T/🖱️canvas-pointer-down/{🦀️.rs,🖌️drawing-session/🦀️.rs}`, `E/🎮️commands/↔️canvas-pointer-move/🦀️.rs` (`ctrl`, `meta`), `E/🖐️gesture-owners/🦀️.rs`, pointer-move literals in `E/🧪️tests`.
- Config: `E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config` (`snapToObjects`, `snapToGrid`; shared with the grid work, which adds `snap_grid_spacing()`).
- UI: `…/🖼️canvas/☑️options/🧲️snapping/🦀️.rs` (new), guide overlay in `…/🖼️canvas/🦀️.rs`, `E/🖥️play-app/🦀️.rs` (`window_measures`).
- Wiring tests (new): `E/🧪️tests/🔬️snapping/🦀️.rs` (mounted by `E/🧪️tests/🔬️canvas-tool`), toggle law in `E/🧪️tests/🔬️unit/🧰️utility-laws`.
- Commands: `E/🎮️commands/{🧲️set-snap-objects,🌐️set-snap-grid}` (new), `E/🎮️commands/🦀️.rs`, `E/{🦀️.rs,🛂️manifest,🧾️bounded-commands,🔏️proof-catalogs,🗣️terminology}`, `E/🧪️tests/🔬️unit/⌨️command-laws`.

## To verify next

1. Compile the draw editor crates.
2. Run the geometry tests and the benchmark (`--release`, ignored tests), the mounted scene tests, the `snapping_wiring` tests, the toggle law and the canvas window config tests.
3. In the playground: move, resize, draw, pen and node drag with both toggles.
