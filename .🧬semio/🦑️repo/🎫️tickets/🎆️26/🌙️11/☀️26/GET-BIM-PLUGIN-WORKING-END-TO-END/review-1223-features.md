# Review: duplicate type, material colour, `tagUntagged` (static read, nothing compiled)

Read as the compiler would: `built-1223-types.md`, `built-1223-tags.md`.

## Result
- No compile error found; no source file edited. All listed edits are still present in the live tree (mounts, mirror lines, Cargo deps, tables, fixtures, labels).
- Checked: deps and module paths of the commands, entities and families-test crates; called signatures; borrows in `duplicate_types`, `DuplicateSelection` and `tag_untagged::handle`; command/label/fault-notice tables; EN+DE for the new texts; `mod+d` / `alt+g` bound once in the BIM keybinding table (framework shell searched only narrowly).

## Size limit (`sourceBoundary`: 262,144 bytes, 32 files, 4,000 active lines; my walk of `#[path]`/`mod`, tests excluded)
| crate | bytes | files | total lines |
| --- | --- | --- | --- |
| `…-bim-model-bim` (✏️editor) | 279,674 | 18 | 4,235 |
| `…-bim-model-entities` | 259,973 | 24 | 3,398 |
| `…-bim-model-commands` | 130,659 | 25 | 2,213 |

- **Blocks the build:** ✏️editor is 17,530 bytes over; the cargo source admission refuses it (`source.boundary-exceeded`) before rustc, and there is no `unitLimits` override for BIM crates. Fix is a crate split (not done here). Active lines were not measured (total lines only).
- `entities` has 2,171 bytes left.

## Open
- The root `Cargo.lock` lists no `semio-s-artifact-bim-model*` package at all, so the "lockfile not updated" note in `built-1223-tags.md` adds nothing specific to these changes.
- Nothing compiled or run; new tests unverified.

## 🪃️ Fillet and stair turns: compiler-style review (agent bim-features, not compiled)

Checked by reading: imports, move-storey and gesture-test Cargo deps and mirror lines, mutation struct paths and fields (MoveOpening, Set*Axis, SetBeam, Create*), Tool/Step/ToolContext/Rig signatures, config option keys (`tool.option`), exhaustive matches, utility/command/label/notice wiring, DE+EN texts, only one `alt+f` in the BIM plugin, choice labels. The edits from `built-1223-fillet-stair.md` are all present in live (file times after the 14:43 reset). No compile defect found. Both Python oracles: `failed 0`.

Added: shallow L-turn landing refusal.
- `📍️placement/🦀️.rs` `stair_issue` refuses an L turn with `landing_depth < width` (create-stair, set-stair).
- `📍️point/🦀️.rs`: `LANDING_SHALLOW` = `bim.stair.landing`, preview in warning style; notice + EN/DE `fault_stair_landing`.
- `📍️point` fixture key `landings` and a unit test.
- Consequence: a stair wider than its `landing_depth` (default 1 m) can no longer be switched to an L turn until the landing is deepened; the refusal names the field.
- The SQLite round-trip fixtures hold L stairs with width 1.2 and landing 1.1. They are snapshots (no mutation runs on them), left unchanged.

Open: the options rail. `🎛️chrome/🦀️.rs` is held by be94ebc4-e9b6-4f58-b8fd-1157a98e5f37 and listed in `live-overwritten-1223.md`; the change (branch in `tool_option_measures`, `shaping_options`, label `option_radius`) is in `pending-1223-features.patch`, to apply after the restore.

Files of this work that `live-overwritten-1223.md` lists, edited when the feature was built, not touched in this review: `✏️editor/🦀️.rs`, `🔀️args-bridge/🦀️.rs`, `🗣️terminology/🎮️command-and-argument-labels/🦀️.rs`, `🧪️tests/⌨️completeness/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`. A restore must keep their fillet lines (`armFillet`, `ArmFillet`, `cmd_arm_fillet*`, `"fillet"`).

## ☀️ New crates hatch, sun, sheets-dxf, calculated-columns, ifc-styles, ifc-quantity-check: compiler-style review (agent bim-features, not compiled)

Checked by reading: every Cargo dependency path, package name, workspace dependency, `package.workspace` (all resolve to the model workspace), lib/test paths, module mounts, `include_str!` paths, external signatures (expression, part21, DXF codec, plan-linework, sheet-layout, ink, schedules, quantities), borrows, match exhaustiveness, imports. No compile error found.

### `+` joins texts (framework expression)
Inference and evaluation agree; text with another kind stays `operand-kind`. Existing Rust unit tests assert nothing that changes. Outside `calculated-columns`, no fixture or test under flow/draw or the BIM `✳️any` subset mentions `operand-kind`. Fixtures were not re-run here.

### Sun test reference values
`spa-check-1223.py` (`python3 -I`, standard library: Keplerian elements, nutation, parallax, refraction; not the NOAA or Almanac formulae) gives for Boulder, 2003-10-17 12:30:30 UTC-7:
azimuth 194.3376 (typed 194.34024), apparent altitude 39.8879 (39.88838), noon 706.090 min (706.083), sunrise 372.735 (372.717), sunset of 16 October 1040.324 (1040.317); 17 October would be 1038.867, so the "previous day" reading is right.
All within 0.003 degrees and 0.02 min. Unverified: that NREL TP-560-34302 prints exactly these figures (the document was not opened).

### Fixed
`registry-rows-1223.md`: items 22 and 23 named the root `Cargo.toml`, whose `exclude` lists the model workspace; they now name the model `Cargo.toml`. Added the missing hatch member row. Item 28: doc line 29, not 27.

### Registry anchors
Items 28 and 26 rows 3, 5, 6, 7 exist as quoted. Item 23: `WorldSunConfig::default()` is in `🖌️render/🧊️world/🦀️.rs` `framed`; `overlays_of` is in `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs`, not in the render file. Items 23 command, texts and jobs are descriptions without anchors.

### Open: likely clippy warnings in the DXF crate (under `🚪️io`, not edited)
- `🖋️dxf/🦀️.rs` `sheet_dxf_snapshot`: `field_reassign_with_default`; build one literal (`DxfSnapshot { header_vars, tables: DxfTables { .. }, entities, ..DxfSnapshot::default() }`).
- same file, `Page::text`: `too_many_arguments` (8); pass `align: (Anchor, bool)`.
- `✂️clip/🦀️.rs` `clip_path`: `extend_with_drain`; `tail.append(&mut runs[0])`.
