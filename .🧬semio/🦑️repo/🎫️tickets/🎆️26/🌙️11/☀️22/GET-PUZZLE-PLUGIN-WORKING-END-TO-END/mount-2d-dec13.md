# 2D funded mutations: mount plan (2026-12-13)

State: staged and tested only through the testkit mirror (`GET-PUZZLE.../🗑️generated/m2d13s*-pkg`); nothing is mounted in the live crate. Saving only on the coordinator's go.

## Source of truth

`T/ready/m2d13-final/` (written when em12c is green): `engine.rs`, `📐️rows.rs`, `➕️inserts.rs`, `➖️removes.rs`, `🪺️nested.rs`, `🌊️cascades.rs`, `✋️selection.rs`, tests, fixture and `*.base.md5` per file (md5 of the product file each one replaces).

## Target layout under `🧬️mutations/🧳️retained/` (D)

| staged file | product file | action |
| --- | --- | --- |
| `engine.rs` | `🧮️engine/🦀️.rs` | replace |
| `📐️rows.rs` | `📐️rows/🦀️.rs` | replace |
| `➕️inserts.rs` | `➕️inserts/🦀️.rs` | replace |
| `➖️removes.rs` | `➖️removes/🦀️.rs` | replace |
| `🪺️nested.rs` | `🪺️nested/🦀️.rs` | replace |
| `🌊️cascades.rs` | `🌊️cascades/🦀️.rs` | new |
| `✋️selection.rs` | `✋️selection/🦀️.rs` | new |
| (old monolith) | `🦀️.rs` | becomes the thin mount file that declares the child modules with relative `#[path]` and re-exports `Puzzle2dMutationPreparation` |
| (old node-only leaf) | `🟢️node/🦀️.rs` | delete |

The staged engine mounts its children with absolute `#[path]` into the staging folder. Landing rewrites those to the relative paths above, one `#[path="📐️rows/🦀️.rs"] mod rows;` style line each, so no path exceeds 256 characters.

## Where it is mounted

- `🧬️mutations/🦀️.rs` (the dispatch enum) gets `#[path="🧳️retained/🦀️.rs"] pub mod retained;` and `pub use retained::Puzzle2dMutationPreparation;`, without the `cfg(any(test, feature="testkit"))` gate the mirror uses.
- `RetainedMutation<Puzzle2dSnapshot> for Puzzle2dMutation` is then implemented in the mutations crate, which is what `protocol::typed_root_retained!(Puzzle2dPlaySnapshot; diff Puzzle2dDiff; mutation Puzzle2dMutation);` at `✏️editor/📸️snapshot/🌱️play-snapshot-authority/🦀️.rs:241` needs. Check at landing that this line compiles against it; it is the only `typed_root_retained!` use for 2D.
- `🧬️mutations/📦️packages/🦀️rust/Cargo.toml` already lists `semio-s-plugin-puzzle-retained`; the engine adds one dependency line (`semio-framework-diagnostic` for `Severity`), which the lock scripts must refresh.
- Product edits that land together: the cold texts (`🧱️records/🦀️.rs`, `🔌️handle/🪢️connect-handles/🔺️diff/🦀️.rs`, already saved); `puzzle2d_handle_rim` and `puzzle2d_points_distance` in `🧬️schema/🦀️.rs` (already saved).

## Old path to delete

- `🧳️retained/🟢️node/🦀️.rs`.
- The testkit-only mounts in the mirror files of the generated packages (they are staging, not product).

## Product tests that run over it

- `🧳️retained/🧪️tests/🦀️.rs` and `🔬️strict/🦀️.rs` (retained-mutation test target): every case against the cold path.
- `🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (cold mutation unit tests; covers the handle rim and distance split).
- The editor snapshot tests under `✏️editor/📸️snapshot/` that build `Puzzle2dPlaySnapshot`.

## Guards before the go

- The engine is the only file that names `Severity`, `RetainedDiagnostic*` and the diagnostic list; check no `testkit`-only item leaked into the un-gated mount.
- Run the lock scripts for the mutations package once, then `cargo check --lib` without testkit, then the retained-mutation tests with testkit.

## Live files saved since the landing pause (02:40)

- 03:02:58 `🧬️mutations/🧳️retained/🧪️tests/🔬️strict/📏️work.rs`: the tightened selection quote law and the turn-growth law (my edit, made before I had read the pause). It is not reverted. From now on tests change only in `🗑️generated/m2d13s7-tests`, which `m2d13s7-pkg/Cargo.toml` runs, and the live copy stays as it is until the pause is lifted.
- Earlier, before 02:40 and unchanged since: `🧳️retained/🧪️tests/🦀️.rs`, `🔬️strict/🦀️.rs`, `🔬️strict/🔣️.json` (96 cases), `🧱️records/🦀️.rs`, `🔌️handle/🪢️connect-handles/🔺️diff/🦀️.rs`, `🧬️schema/🦀️.rs` (rim and distance split).
- The far drift text is shortened to 8 parts (no trailing " their connection was recorded under") in m2d13s7 only, until `RETAINED_DIAGNOSTIC_PARTS` is 9 on the live framework; the cases it touches differ in the message text until then.

## Before the go

- `DRIFT_FAR_PARTS` in the engine must get its ninth part back (`Text(" their connection was recorded under")` after `Detail(3)`) once `RETAINED_DIAGNOSTIC_PARTS` is 9 on the live framework; the staged copy under test has 8 parts. The landing version matches the cold text word for word; the `const _` spec check then proves 9 parts fit at compile time.
- `turn_state()` in the engine is behind `#[cfg(any(test, feature = "testkit"))]`.

## Final form (supersedes the layout table above)

`T/ready/m2d13-final/` mirrors `🧬️mutations/🧳️retained/` exactly, like 3D: the engine is the root `🦀️.rs` and mounts its children with relative `#[path="📐️rows/🦀️.rs"]` style lines (rows, inserts, removes, nested, cascades, selection); `🧪️tests/` holds the tests, the 96-case fixture and the strict laws. The old `🧮️engine/🦀️.rs` and `🟢️node/🦀️.rs` are deleted. `base.md5` lists the md5 of every product file each staged file replaces (`absent` for new ones) and of the two files to delete; `land.sh` checks every md5 first, then copies file by file, then deletes. It is not run until the go.

The product `🧬️mutations/📦️packages/🦀️rust/Cargo.toml` already depends on `semio-framework-diagnostic`, the geometry and graph-drawing crates arrive through the schema crate; no Cargo edit is needed beyond the lock refresh. The ninth far-drift part is restored in the final engine; the staged package under test (`m2d13s7-pkg`) still runs the shortened 8-part text, so the final engine itself has not run: it differs from the tested one by exactly that part.
