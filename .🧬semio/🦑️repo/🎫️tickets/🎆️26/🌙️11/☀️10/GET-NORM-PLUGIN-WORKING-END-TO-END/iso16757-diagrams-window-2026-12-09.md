# ISO 16757 diagrams window and geometry window (2026-12-09)

Status: NOT compiled. Disk had 5 GiB free (< 9 GiB required), so all work is static; the coordinator sweep must run `check --tests` for the iso16757 editor and viewer crates.

## 1. Diagrams window
- New `✏️editor/🪟️windows/📈️diagrams/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`): `WINDOW_DIAGRAMS`, `BODY_DIAGRAMS = norm.iso16757.play.diagrams`, `definition()`, `all()`, `render()` (DIN 16798 pattern, flat windows layout).
- New `👁️viewer/🪟️windows/📈️diagrams/🦀️.rs` (+ unit test), body `norm.iso16757.view.diagrams`, `LiveRequest` render.
- Editor root: `use windows::{diagrams, viewport}`, dispatch arm in `render_body` (focus or worst), `.window_kind_def(diagrams::definition())`, `pub mod diagrams`, and the `norm_live_editor!` `diagrams =` now calls `diagrams::all`.
- Viewer root: dispatch arm, `.window_kind_def`, `pub mod diagrams`.
- Live/report path: scene `diagrams` was already wired into both `norm_live_editor!` and `norm_viewer_surface!`; nothing missing.
- Layout: role `diagrams` added to the Product mode in `🖐️handcrafted/🦀️.rs` (desktop tab stack with viewport, tablet and mobile tabs); both handcrafted fixtures `🔣️.json` list it.
- Tests: editor integration mounts the new unit test; manifest test count 6 -> 7; `every_declared_body_key_renders` includes the diagrams body.

## 2. Geometry window
`🖐️handcrafted/🪟️windows/📐️geometry/🦀️.rs` rewritten (52 -> about 215 lines). Keeps the detailed and symbolic elevations and the editable body dimensions; adds, from model fields only: text alternative (`.text.summary`), representations (count, extent, volume, units), construction tree (transform translation and rotation, Boolean operator, reference, primitive parameters), placed primitives (dimensions, origin), placement (world origin from `Layout`, persisted placement with yaw or default row layout, frame), spaces and surfaces (kind, bounds, volume), connection points, parameter bindings, geometry checks as glyph plus word with utilisation, and a table twin (`.table`). en and de throughout.
Tests: geometry added to the text-alternative/table-twin test; fixture vocabulary gains Representations/Darstellungen and Placement/Platzierung (editor and viewer).

## Changed files (under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/`)
- created: `✏️editor/🪟️windows/📈️diagrams/🦀️.rs`, `✏️editor/🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs`, `👁️viewer/🪟️windows/📈️diagrams/🦀️.rs`, `👁️viewer/🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs`
- edited: `✏️editor/🦀️.rs`, `👁️viewer/🦀️.rs`, `🖐️handcrafted/🦀️.rs`, `🖐️handcrafted/🪟️windows/📐️geometry/🦀️.rs`, `✏️editor/🧪️tests/🧩️integration/🦀️.rs`, `✏️editor/🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs`, `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json`, `👁️viewer/🧪️tests/🖐️handcrafted/🔣️.json`
