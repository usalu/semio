# Split of the BIM test crates that are over the source limits (2026-12-23)

Done in `~/.frz/tests1223` (copy of the live plugin). **Nothing was compiled or run.** Patch: `split-tests-1223.patch` (`patch -p1 --dry-run` is clean on live). Workspace, script and lock rows: `registry-rows-1223.md`. Without the workspace members the new crates do not build.

Paths: `A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `A/✏️editor`.

## How it was measured

`split-tests-1223-measure.ts` calls `readRustSourceClosureV1` and `rustSourceCountsV1`, the same pair the build admission calls. `include_str!`/`include_bytes!` files count only as `embedded` (ceiling 256 files / 16 MiB), not toward bytes, files or lines. `fixture_text!` files are read at run time and are not counted. No `unitLimits` row names a BIM crate. Limits: 262,144 B, 32 files, 4000 lines.

## Before (live) and after

Bytes / files / lines. `test` = `cfg(test)` with the crate's features; `testkit` = library built with `testkit`.

| Crate (`semio-s-artifact-bim-model-…`) | Before test | Before testkit | After test | After testkit |
| --- | --- | --- | --- | --- |
| `v1` | 339,396 / 19 / 4837 | 24,035 / 5 / 244 | 137,541 / 11 / 1987 | 22,603 / 5 / 224 |
| `bim` | 288,204 / 22 / 4288 | 272,880 / 16 / 4047 (also over) | 251,212 / 17 / 3695 | 250,836 / 16 / 3686 |
| `dispatch-context` | 323,855 / 33 / 5505 | 214,844 / 19 / 3670 | 218,383 / 23 / 3786 | 212,677 / 19 / 3638 |
| `gestures-tests` | 316,330 / 29 / 5235 | 6,697 / 2 / 136 | 212,914 / 20 / 3460 | 4,649 / 2 / 100 |
| `editor-tests` (new) | | | 121,380 / 11 / 1757 | |
| `examples-tests` (new) | | | 97,847 / 6 / 1396 | |
| `dispatch-context-tests` (new) | | | 107,616 / 12 / 1767 | |
| `gestures-editing-tests` (new) | | | 104,034 / 11 / 1798 | |
| `fixture` (new, library) | | | 20,184 / 3 / 336 | 20,184 / 3 / 336 |

Still tight: `bim` has 10.9 KB and 305 lines left, `dispatch-context` 214 lines. Both are above the 90 % warning.

Not touched: `incremental-tests` is **not** over on live (241,388 / 18 / 3845; above the 90 % warning on bytes and lines). `coordination` is over on live (261,802 / 31 / 4438) and belongs to the batch-0 session.

## Moved test mounts

The test files stay where they are; only the mounts moved.

| New crate (folder of `📦️packages/🦀️rust`) | From | Mounts |
| --- | --- | --- |
| `editor-tests` (`E/🧪️tests/🔬️unit`) | `v1` | `editor::bim::{unit_tests, refresh_scope_tests, demand_tests, edit_cost_tests}` |
| | `bim` | `editor::bim::gestures::split::tests`, `panels::properties::data::tests`, `commands::{canvas_pointer_move_laws, canvas_pointer_up_laws, canvas_double_click_laws}::tests` |
| `examples-tests` (`A/📚️examples/🧪️tests/🔬️unit`) | `v1` | `examples::{checks, house::tests, office::tests, demo::tests}` |
| `dispatch-context-tests` (`E/📮️dispatch-context/🧪️tests/🔬️unit`) | `dispatch-context` mirror | `modes::edit::windows::{plan, world::envelope, world, section, schedule, sheet}::tests` |
| | source files (the `#[cfg(test)] mod tests;` lines are removed) | `windows::family::tests`, `panels::{outliner, library}::tests`, `transient::tests` |
| `gestures-editing-tests` (`E/🧵️gestures/🧪️tests/✂️editing`) | `gestures-tests` | `gestures::{select, reshape, transform, corner, fillet, matching, wall_joins, clipboard, duplicate}::tests` |

`completeness_tests` and the entity tests stay in `v1`. The prompts, tool options, edit mode and starter tests stay in `dispatch-context`.

## Fixture

`bim` was over even without tests (testkit build), so the fixture is split. New library crate `fixture` (`E/🧪️tests/🧰️fixture`) owns `…/🏗️model/🦀️.rs`: model variants, `Rig`, `support`. `E/🧪️tests/🧰️fixture/🦀️.rs` keeps `context` (needs the app) and re-exports the rest, so **no consumer path changes**. `bim` depends on it optionally through `testkit` and as a dev-dependency.

## Other edits

- `fixture_text!` paths in the family and schedule tests and the asset paths in the four example files follow the new manifest depth.
- The doc line of the edit-cost measurement now names `editor-tests`.
- Unused imports of the old fixture head are dropped in the model file.

## Test names

2479 `#[test]`/`#[async_test]` functions in all BIM crates before and after, same multiset of (module path, source file): none lost, none added, none doubled. One normalization: the 37 tests formerly mounted inside a source file had `…::component::tests::…` paths and are now `…::tests::…`. Name filters on the parent module still match. Per-test list of the eight crates: `split-tests-1223-names.md`. Collected by `split-tests-1223-names.ts` (parses cfg-selected source; it is not `cargo test -- --list`). Macro-generated tests are not seen by it.

## Merge with batch 0 (`~/.frz/features1223`)

Applying the patch on top of that copy rejects two hunks:

1. `E/📦️packages/🦀️rust/Cargo.toml`, the `testkit` line: keep batch 0's line and append `"dep:semio-s-artifact-bim-model-fixture"`.
2. `E/🧪️tests/🧰️fixture/🦀️.rs`: batch 0 added `cut_hatch: None, surface_hatch: None` to the `Material { … }` literal in `model()`. Take this patch's file and add the two fields in `🏗️model/🦀️.rs`.

Also add the `commands-core` dependency lines listed in `registry-rows-1223.md`. All other hunks apply.

## Unverified

- Compilation and test results of everything. In particular: item visibility for the four test modules that moved out of their source files, the dependency lists of the new crates (checked by crate name against the mounted files only), feature unification, and unused-dependency or unused-import lints.
- `Cargo.lock` of the model and bridge workspaces.
- Whether `A/🔮️oracles/🔣️.json` needs a new row (its host packages are production crates; no change made).
