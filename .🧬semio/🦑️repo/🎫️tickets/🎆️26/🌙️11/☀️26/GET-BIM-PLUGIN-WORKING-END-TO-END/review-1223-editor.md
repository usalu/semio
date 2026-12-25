# 🔍️ Static review of the 1223 editor, viewer, render and inference code (2026-12-23)

Copy `~/.frz/features1223-r1`. **Nothing was compiled.** A clean result here does not show that the code compiles.

## Fixed
| File (below `✳️any`) | Error |
| --- | --- |
| `✏️editor/🧵️gestures/🎯️select/🦀️.rs` | `SetStair` literal lacked `winders` |
| `✏️editor/🧵️gestures/🖼️viewports/🦀️.rs` | `SetViewport` literal lacked `detail_number` |
| `✏️editor/🎮️commands/🎨️view-graphics/🦀️.rs` | `FromValue`, `ToValue` imported twice (E0252); the `value_derive` line is gone |
| `✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs` | `report` imported twice |
| `✏️editor/🎮️commands/📊️export-schedule-csv/🦀️.rs` | `Schedule`, `ScheduleTable` not imported |
| `🧬️schema/💡️inferences/🧾️calculated-columns/🦀️.rs` | both `schedule_of` calls lacked the `bodiless` argument (the crate is not a workspace member, so nothing would have shown it) |

The six edited files parse with `rustfmt` (nightly-2026-07-20). The earlier parse of all files in these folders reported no error.

## Open
- `🧊️element-solids/🧪️tests/🔷️outlines/🦀️.rs`: `after` and `displace` lack `Foundation`, `Terrain`, `Pad`. The test will not compile. It needs a `bodiless` fixture sample per family and a decision on what a bodiless terrain or pad reports.
- Manifests and mounts (other agent): the `mut-any-*` paths, `export-model` not a workspace member, and `🚪️io/📤️export/🏗️ifc/🏞️site/🦀️.rs:6` (`io::export::ifc::data` is not reachable from the crate that mounts it, to be checked).
- Not checked against a compiler: expression types, borrows, moves, trait bounds, macro expansions, trait-method imports for framework traits.

## Method
Scripts in the session scratchpad, derived from `review-1223-schema-check.js`: paths, struct literals, arity, match arms, names used without an import, duplicate items, imports, fields and arms, array lengths, changed signatures and struct field types against `features1223-base`, label names.

The remaining script findings are false positives (glob re-exports of `graph-plan` and `underlay-commands`; tree-sitter parse of `dyn`/associated-bound syntax) or also occur in `features1223-base`.

## Outlines test: Foundation, Terrain, Pad (2026-12-23, not compiled)
Resolves the first open item above and the `solid_value` item of `conflicts-schema.md`. Paths below `✳️any` in `~/.frz/features1223-r1`.

**What a bodiless one reports** (finding `body.missing` in en/de and a striped stand-in in 3D and plan; `body.no-place` without a finite position):

| Family | Bodiless when | Quantities and totals |
| --- | --- | --- |
| Foundation | no body from its layout | none; foundations have no quantity node, so `missing` stays 0 |
| Terrain | its mesh is empty | none, not counted |
| Pad | `pad_cuts` is false (level or batter not finite, batter negative, outline without area) | none, not counted; a pad that cuts has no solid node of its own |

Terrain and pad stand-ins sit on the lowest storey of the first building on the site, in building coordinates.

**Changed**: `🫧️stand-ins` (`ground_storey`, `pad_cuts`, site to building coordinates), `🕸️model-graph` `🧭️plan` (`storey_of_solid`, ground storey parent, pad nodes), `🧮️compute` (terrain without a mesh falls through to the stand-in, dependencies), `🎯️dirty`, `🧪️tests/🔷️outlines` (Rust arms and checks, `🐍️.py`, fixture `bodiless` and new `stand_in_volumes`).

**Verification**: expected volumes (Foundation 0.2, Terrain 4.0, Pad 0.16 m³) are closed forms evaluated with `python3 -I` from the reference's own definitions, which also regenerated the old `bodiless` samples unchanged. The whole reference `🐍️.py` was **not** run (`numpy` is missing under `-I`). `rustfmt` parses the edited Rust files. Nothing was compiled or tested.

**Open**
- A pad naming a missing terrain, and a terrain or pad on a site without a building or storey, have no storey and are still reported nowhere.
- `pad_cuts` does not cover every refusal of `TerrainModel::set_pad` (an outline it cannot triangulate).
