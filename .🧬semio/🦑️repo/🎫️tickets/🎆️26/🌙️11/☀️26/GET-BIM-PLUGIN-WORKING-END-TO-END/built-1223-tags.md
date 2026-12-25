# 🔖️ Tag all untagged (agent bim-features)

Command `tagUntagged` (no schema change): tags every untagged element of the chosen categories on the working storey (or the detail plan shown) at its reference point (offset 0), as one edit; creates the standard annotation style first if the model has none; notice with the count; refusals `bim.tag.none-untagged`, `bim.tag.category-unknown`. Hidden elements are skipped. Edit-size limits via `session::admitted`.

Reachable by: command table (palette, footer "document"), plan and world context menu, hotkey Alt+G. Categories: doors, windows, openings, walls, curtain-walls, columns, beams, slabs, roofs, stairs, railings, spaces, grids.

Anchor = `annotation_layout::anchors::reference_point` (stairs: flight start; slabs/roofs/railings: vertex mean, not area centroid). Railings without an own path (they follow a host) have no reference point and are skipped.

## Files (A = BIM subset root, E = A/✏️editor)
New:
- E/🎮️commands/🔖️tag-untagged/🦀️.rs
- E/🎮️commands/🔖️tag-untagged/🧪️tests/🔬️unit/🦀️.rs
- A/🧪️tests/🧫️fixtures/🔖️tag-untagged/🔣️.json (written by T/tag-anchors-1223.py)
- T/tag-anchors-1223.py

Changed:
- E/🎮️commands/📦️packages/🦀️rust/Cargo.toml and 🪞️mirror/🦀️.rs (deps mut-any-139, mut-any-94; module)
- E/🦀️.rs, E/📋️manifest/🦀️.rs, E/🔀️args-bridge/🦀️.rs, E/📢️fault-notices/🦀️.rs, E/🖥️play-app/🦀️.rs
- E/🗣️terminology/🎮️command-and-argument-labels/🦀️.rs, E/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs
- E/🧪️tests/🔬️unit/🦀️.rs, E/🧪️tests/🎯️refresh-scope/🗂️fixtures/🔣️.json
- E/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml (dev-dep quantities) and 🪞️mirror/🦀️.rs

## Verified
- Expected anchors computed independently with `python3 -I` (stdlib only; Shapely is not installed).
- Edited Cargo.toml files parse as TOML.

## Untested
- Nothing compiled or run: no cargo build or test, no app run (palette, menu, Alt+G, German notice).
- Workspace lockfile not updated for the new internal dependencies.
- If a window hides elements and nothing is selected, the editor's dispatcher replaces the "nothing untagged" refusal with `bim.selection.hidden` (same as other selection-free edits).
- Commands crate size after the change is under the 262,144-byte / 32-file limit by source count (about 126 KB, 25 files).
