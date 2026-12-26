# 🔎️ Reading of packages A, B and D (25 December 2026)

Source read against `ccy-p-base`. Nothing was compiled, built or run; no git.

## Fixed

**D**: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🎯️select/🦀️.rs`, `Select::key`.
Backspace with a focused grip that was not a corner reshaped the region or line: on a segment middle it inserted a new corner and dropped the arc, because `reshaped_detail` was called with `alter = true` and only corners count as removal. On an insulation or break end it raised a "rejected" notice. Now only a corner grip is removed; on any other grip the key is taken and does nothing, so it does not fall through to deleting the whole item. No test covers this yet.

`pkg-D-ccy-1225.patch` did not exist when this was written; check that the patch contains the four added lines.

## A and B

No defect found that needed an edit. B needs nothing carried over to `ccy-pC`.

## What was checked

- A: placement, map, copies, move, rotate, align, pin guard, transform and duplicate gestures, context menu, DXF button and chord, empty conflicts labels (EN and DE); the signatures and crate edges those touch.
- B: every Rust use of `StairFlight::UTurn`, the turn field codecs and property, the SQLite column order (write and read agree), mirroring, `stair()` callers. Fixtures, assets and Python oracles were not read.
- D: ring helpers, drafting tools, detail grips, select tool, options rail, pick lists, `setToolOption`, fill colour, line style, DXF; new imports and the hatch crate edge. The drafted tests and `Cargo.lock` entries were not read.

## Notes, not changed

- D: a plain number typed while a grip is focused moves the grip that far along +x.
- A and B both edit `🧙️modify/🗺️map` and `🧙️modify/👯️copies`; A and D both edit `🎛️chrome`. The hunks seen are in different places, but no merge was tried.
