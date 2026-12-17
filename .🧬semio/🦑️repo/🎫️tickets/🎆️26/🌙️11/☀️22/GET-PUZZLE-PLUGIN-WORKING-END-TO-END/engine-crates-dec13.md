# Engine crates for the retained edit engines (3D, 2D, 5D), 2026-12-13

Ticket folder: this folder. Ready files: `ready/engine-crates/` (3D complete, 2D and 5D as plans with exact snippets). Nothing in the live tree was changed. Type-check of the 3D shape: `🗑️generated/eng13-3d-1.log` (copy package `🗑️generated/eng13-3d-pkg`, engine snapshot `🗑️generated/eng13-3d-ret` taken from `ready/m3d13-wip`).

## 1. The orphan rule decides the layout: the engine cannot be a separate crate above the enum

The engine of each dimension consists of two impls:

1. `impl RetainedMutation<PuzzleNdSnapshot> for PuzzleNdMutation { type Preparation = PuzzleNdMutationPreparation; }` (trait from `semio_os_kernel`, both type arguments belong to other crates or to the enum crate)
2. `impl RetainedMutationPreparation<PuzzleNdSnapshot, PuzzleNdMutation> for PuzzleNdMutationPreparation`.

- Impl 1 is legal only in the crate that defines the enum (or in the crate that defines the snapshot, which sits below the enum and cannot name it). It must name `Preparation`, so the preparation struct must be defined in the enum crate or below it.
- Impl 2 is legal in the crate that defines the preparation struct. Its body matches the enum variants and builds `Vec<PuzzleNdMutation>` inverses (3D: `type Inverse = Vec<Puzzle3dMutation>`), so it needs the enum and therefore sits in the enum crate or above it.
- Both together force: preparation struct, both impls and all engine code live in the enum crate. A crate above the enum (engine crate E depends on enum crate T) fails because T must name `E::Preparation` (cycle). A crate below fails because the engine must name the enum. A generic or trait indirection does not help: the engine constructs enum values and matches on variants.
- The product also needs it ungated: `typed_root_retained!(PlayRoot; diff D; mutation M)` (2D `play-snapshot-authority`, 3D and 5D equivalents) emits `RetainedMutation<PlayRoot> for M` with `TypedRootMutationPreparation<PlayRoot, M>`, which requires the inner impl. The gate on `mod retained` gave E0277 for 2D; the coordinator removed it. So `mod retained;` and `pub use retained::PuzzleNdMutationPreparation;` are mounted without any cfg at the root of the enum crate; this is also where the macros see the name.

Smallest clean split therefore: the engine goes into the enum crate (`#[path]` modules next to the enum, as in 2D `D`), and the enum crate is made small enough around it: only things that do not name the enum may move below it (payload leaves whose own source does not mention the enum, unit-test-only mounts), test-only closures move out as `[[test]]` targets or tests crates, and anything that only uses the enum moves above it (io modules, play-snapshot adapters).

## 2. Measured closures (gate readers; limits 262144 B / 32 files / 4000 lines)

| Dimension | Enum crate | wasm lib now (B / files / lines) | test config now | engine to add | projected wasm | projected test config |
|---|---|---|---|---|---|---|
| 3D | `semio-s-artifact-puzzle-3d-mutations` | 54663 / 9 / 477 | 105.9 KB / ~1170 lines | wip 133 KB rs, 7 files, ~1700 lines (tests rs 18 KB + json 40 KB are a separate `[[test]]` unit) | measured with wip: 188594 / 16 / 2168 | measured: 239857 / 21 / 2863 |
| 2D | `semio-s-artifact-puzzle-2d-mutations` | 116334 / 21 / 1873 (incl. old draft D 41.7 KB) | 176763 / 25 / 2628 | wip 118.5 KB (engine 52.8, rows 24.6, inserts 10.8, removes 11.5, nested 11.2, cascades 7.6) plus delete-node, remove-node-handle and 3 selections (est. +30 KB) | 116.3-41.7+118.5 = 193 KB, with leaves about 223 KB | 176.8-41.7+118.5 = 253.6 KB, with leaves about 283 KB: over |
| 5D | `semio-s-artifact-puzzle-5d-mut-any-5` | 153947 / 26 / 2336 | 192791 / 43 / 2868 | engine 54.9 + listed 52.1 + leaves 37.4 = 144.4 KB (+ ~25 KB growth) | about 300 KB: over | about 340 KB: over |

The 1.2 MB of the 3D mutation directory is the seven payload crates (catalog, object, pose, reference, selection, volume, vortex), which already are separate crates; the enum crate itself is small. The engine fits there in 3D; in 2D and 5D room must be made.

## 3. 3D: complete plan (ready files in `ready/engine-crates/3d/`)

No new package, so no new member and no new package line in any lock. Changes (all in the existing package `semio-s-artifact-puzzle-3d-mutations`, root `M = 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations`):

1. `M/🦀️.rs` (ready: `🦀️.rs.new`, base md5 in `🦀️.rs.new.base.md5`): one new region after the Tests region:
   `#[path = "🧳️retained/🦀️.rs"] mod retained;` and `pub use retained::Puzzle3dMutationPreparation;`, no cfg. Submodules (`rows`, `inserts`, `removes`, `nested_rows`, `cascades`, `selection`) are mounted by the engine root `M/🧳️retained/🦀️.rs` with `#[path]` as in the wip (`📐️rows`, `➕️inserts`, `➖️removes`, `🪺️nested`, `🌊️cascades`, `✋️selection`), tests in `M/🧳️retained/🧪️tests/{🦀️.rs,🔣️.json}`.
2. `M/📦️packages/🦀️rust/Cargo.toml` (ready: `Cargo.toml.new`, base md5 beside it): `[dev-dependencies]` get `semio-framework-value-clone-source-testing = { path = "<13x ../>🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust" }` and `semio-framework-trace = { workspace = true }`; a new `[[test]] name = "retained-mutation"`, `required-features = ["testing"]`, `path = "../../🧳️retained/🧪️tests/🦀️.rs"`. Normal dependencies and the `testing` feature need no change (the type-check package uses the real dependency list).
3. Engine files: `ready/m3d13-wip/*` goes to `M/🧳️retained/*` (a728356e305b7d3b1 owns the content; the layout above is the module layout; the old files under `M/🧳️retained` are replaced).
4. Lock `🧊️3d/Cargo.lock`, package `semio-s-artifact-puzzle-3d-mutations`, `dependencies = [ ... ]`: insert `"semio-framework-trace",` after `"semio-framework-schema-state",` and `"semio-framework-value-clone-source-testing",` after `"semio-framework-value",`. Both packages already exist in this lock (lines 4732 and 4813), so no `[[package]]` block is added. Refresh offline with `crate-split-locks.sh` (workspace only) and compare against these two lines.
5. Other locks that list the 3D mutations package (2d, 5d, bridge, fixture-sweep, hub): no change, because dev-dependencies of a non-member path crate are not recorded there.
6. The product: `Puzzle3dMutationPreparation` is exported at the crate root without gate. The typed-root macro for the 3D play snapshot resolves `RetainedMutation<Puzzle3dSnapshot> for Puzzle3dMutation` through it.

Resulting closure with the current wip: wasm 188594 B / 16 files / 2168 lines (room 73.5 KB, 1832 lines); test config 239857 B / 21 / 2863 (room 22.3 KB, 1137 lines). Margin for test config is thin when a728356e305b7d3b1 adds cascades and selections (cascades are 2.2 KB so far). Relief if needed, in this order:
- Move `io/binary` wire-format guard (5.7 KB) and `io/binary` unit (3.3 KB) mounts into `[[test]]` targets (they are cfg(test) mounts of the io files).
- The lib unit tests (`🧪️tests/🔬️unit` 34 KB, `🔬️committed-fixtures` 7 KB) cannot become `[[test]]` targets as they are: the enum has `#[cfg_attr(test, serde(tag = "mutation", rename_all = "camelCase"))]` while the derive is under `any(test, feature = "testing")`, so an integration test sees the untagged shape. Aligning the attribute to `any(test, feature = "testing")` first (all JSON consumers under `testing` must be checked) would free 41 KB. Not part of the ready set, because it changes serialized shape under the `testing` feature.

## 4. 2D plan (draft in `🗑️generated/m2d13d-wip`, agent a19bcb1680c479592)

Engine stays in `semio-s-artifact-puzzle-2d-mutations` (D = `M2/🧳️retained`, already mounted by one line in its mirror, now ungated). Required: the test config must lose at least 25 KB (projected 283 KB with the three selection leaves), the wasm closure fits (about 223 KB).
1. Move the two cfg(test) mounts out of the lib closure as `[[test]]` targets of the same package, precedent: the existing target `typed-json`:
   - `🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs` (17.8 KB, 194 lines; mounted from the crate mirror) as `[[test]] name = "retained-clone"`, `required-features = ["testkit"]`. It only uses `schema::testkit` and `snapshot::Puzzle2dSnapshot`, both re-exported by the crate.
   - `🧬️schema/🧬️mutations/…/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️wire-format-guard/🦀️.rs` (5.6 KB) as `[[test]] name = "wire-format-guard"`.
   Together 23.4 KB and 297 lines: projected test config 283 - 23 = 260 KB. This is too tight; also:
2. The unit tests `🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (36.9 KB) need the same attribute alignment as in 3D (the 2D enum has the same `cfg_attr(test, serde(tag …))`). With it, the test config falls to about 223 KB.
3. Manifest: no new dependencies besides the existing dev-dependencies of the retained-mutation target; the two new `[[test]]` entries; no new package, no lock line besides what a19bcb1680c479592 adds for `semio-framework-value-clone-source-testing` / `semio-framework-trace` in the 2D workspace lock (package `semio-s-artifact-puzzle-2d-mutations`, exact lines as in 3D step 4; plus the same two names in the hub, fixture-sweep and bridge locks that list the 2D mutations package).
4. The orphan rule is already satisfied in `D` (impl in the enum crate).

## 5. 5D plan (engine in `🧬️schema/🧬️mutations/🧳️retained`, agent a26ca069c2165eb05)

Measured inputs. Enum crate `semio-s-artifact-puzzle-5d-mut-any-5`: wasm 153947 B / 26 files / 2336 lines, test config 192791 / 43 / 2868. Engine today: `🦀️.rs` 54.9 KB, `🪜️listed` 52.1 KB, `🧱️leaves` 37.4 KB = 144.4 KB; planned final about 190 KB (41 types, splice +25 KB, selections, index). Tests `🧪️tests` 17 KB rs + 76 KB json are a separate `[[test]]` unit and do not count.

What can leave the enum crate (verified against the orphan rule):
- Below the enum: `🔀️splice-scene-rows` 10.1, `🔀️splice-scene-row-batch` 2.9, `🧮replace-fastener-geometry` 5.6 KB with diff/inverse (their leaf sources do not name the enum; only their `🧪️tests` do). About 19 KB, new crate `semio-s-artifact-puzzle-5d-scene-rows` at `🧬️schema/🧬️mutations/🔀️splice-scene-rows/📦️packages/🦀️rust`, tests to a tests crate above.
- Above the enum: `🧬️schema/🎞️play-snapshot` + `🌉️play-codecs` 14.6 KB (the play snapshot type is local there, so its `impl MutationDiff<PlaySnapshot> for Puzzle5dDiff` and `typed_root_retained!` are legal). New crate `semio-s-artifact-puzzle-5d-play-snapshot` at `🧬️schema/🎞️play-snapshot/📦️packages/🦀️rust`; six mirrors repoint `pub use ...mut_any_5::...::play_snapshot` to it.
- Cannot leave: `io/💾️binary/🧬️mutations` and `io/📝️text/🧬️mutations` (33.6 KB incl. grammar/protocol): they contain `impl protocol::OpText for Puzzle5dMutation` and `impl OpBinary for Puzzle5dMutation`, foreign traits on the foreign-to-everywhere-else enum, so the same orphan rule keeps them in the enum crate. The four selection families (27 KB source plus diff/inverse) name the enum in their leaf source (inverse returns mutations) and stay too.
- Test config: the create-part/delete-part test mounts and `🔬️committed-fixtures` (8 KB each) move to a tests crate above (like `semio-s-artifact-puzzle-2d-selection-tests`); this only affects the test config.

Budget with the engine inside the enum crate (option A, as in 3D/2D): enum crate after all moves = 153.9 - 19 - 14.6 = about 120 KB, plus engine 190 KB = about 310 KB wasm, 48 KB over the 262144 limit even after every legal move. So 5D cannot use option A.

Option B for 5D (recommended): split the engine along the part that names the enum. `🦀️.rs` core (54.9 KB) and `🪜️listed` (52.1 KB, no enum references) become a crate `semio-s-artifact-puzzle-5d-retained-engine` above the payload crates and below the enum, generic over the mutation type: `Puzzle5dMutationPreparation<M: Puzzle5dRetainedLeaves>`, with `impl RetainedMutationPreparation<Puzzle5dSnapshot, M> for Puzzle5dMutationPreparation<M>` (legal: the preparation type is local). The enum crate keeps only the variant table (`🧱️leaves`, 37.4 KB, the only part that matches variants, as `static` specs) with `impl Puzzle5dRetainedLeaves for Puzzle5dMutation` and the one-line `impl RetainedMutation<Puzzle5dSnapshot> for Puzzle5dMutation { type Preparation = Puzzle5dMutationPreparation<Puzzle5dMutation>; }` plus `pub use ... Puzzle5dMutationPreparation` (ungated). Closures: enum crate about 120 + 37 + small = about 165 KB (room about 95 KB, 100 KB with the tests crate); engine crate 107 KB now, about 150 KB at final size. The code change for a26ca069c2165eb05: `pub(crate) type M = Puzzle5dMutation` becomes a type parameter, and `leaves::spec(m)` becomes the trait method `fn spec(m: &M) -> Option<&'static Spec<M>>` (Spec's fn pointers are typed on M). No other design fits the 262144 limit.

Also near the limit: `semio-s-artifact-puzzle-5d-diff` is 3233 lines wasm and 3916 lines max; its retained diff set (`🔺️diff/🧳️retained`, 8.4 + 17.0 + 17.7 KB, about 700 lines) exceeds 4000 lines. By the same orphan rule (`impl RetainedDiff<S> for Puzzle5dDiff` belongs to the diff crate) the relief must come from the diff crate's own tests (move them to a tests crate); 2D diff (100 KB wasm, +58 KB) and 3D diff (135 KB, +26 KB) fit.

## 5b. Shared selection index and message cursor (a728356e305b7d3b1)

Place: a framework crate, because it carries no Puzzle types and is domain-neutral: `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🎯️selection-index/📦️packages/🦀️rust`, name `semio-framework-replication-retained-selection-index`, a sibling of `🪜️list-editor`, `✂️span` and `🌳️typed-root`; lib path `🦀️.rs`, tests under `🧪️tests`. Dependencies: only the retained crates it extends (`semio-framework-replication-retained`, `semio-framework-value`, `semio-os-kernel` for `RetainedDone/Flight/Reply`), no artifact crate. Consumers add `semio-framework-replication-retained-selection-index = { path = ... }` to the three enum crates (and the 5D engine crate). The 3D wip selection module has 49 Puzzle3d references, so only the generic machinery (phase constants, the `Next` enum, scratch reserve-once helpers, the row-index and message-cursor types) can move; a728356e305b7d3b1 has to cut that API.

Lock edges (new package `semio-framework-replication-retained-selection-index`; one `[[package]]` block, plus its name in the `dependencies` of each consumer package block), the full list of workspace locks that change:
1. `🧰️framework/Cargo.lock` (member of `🧰️framework/Cargo.toml`: one new member line after `🧬️schema`/`🪜️list-editor` siblings, plus the block).
2. `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock`
3. `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` (contains 2d-mutations and 3d-mutations)
4. `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` (contains 5d-mut-any-5 and 3d-mutations)
5. `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`
6. `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
7. `🌎️hub/Cargo.lock`
That is 7 locks (found with `git grep -l '^name = "<enum crate>"$' -- '*Cargo.lock'` for the three enum crates: 2d-mutations in 4 locks, 3d-mutations in 6, 5d-mut-any-5 in 4; union 6, plus the framework workspace). The root `Cargo.lock` and the 200 other workspace locks that contain `semio-framework-replication-retained` do not depend on the new crate and stay untouched. Also `📋️build-owners.json` gets the entry (`repo ./📜️script.ts verify build-owners sync`) and the package lists of the framework workspace.
Other new packages and their locks: 5D relief crates (`5d-scene-rows`, `5d-play-snapshot`, `5d-retained-engine`, a 5D tests crate) appear in the locks that contain `5d-mut-any-5`: `🖐️5d`, bridge, fixture-sweep, hub (4 locks). 2D and 3D create no new package (only dev-dependency lines in the 3D lock, because dev-dependencies of non-member path crates are not recorded in consumer locks).

## 6. Type-check results (what a copy can prove)

- The derive `dsl::Mutations` binds the enum source to its real place in the live tree, so a copied enum crate cannot pass (`eng13-3d-1/2.log`, 38 times "Mutations leaf source must match its aggregate workspace and declared component owner"); not worked around.
- 3D, engine against the mirrored enum (mkpkg shape: real enum file by `#[path]`, engine mounted as sibling of the real root, engine files = snapshot `eng13-3d-ret` of `ready/m3d13-wip`): `cargo check --tests --features testing` exit 0 (`eng13-3d-4.log`), `cargo check --lib` without testing exit 0 (`eng13-3d-5.log`), ungated mount, wasm-relevant lib build included. Child-mount privacy was reasoned, not compiled: the engine's `use super::{Puzzle3dMutation, Puzzle3dSnapshot, Puzzle3dDiff}` and `super::super::{DragSelection, ...}` resolve to private `use` items of the enum file, which child modules may see. The real check of the final shape (engine mounted inside the enum file) happens right after landing.
- 2D, the moved retained-clone and wire-format-guard tests as `[[test]]` targets against the real crate (wrapper package `eng13-2d-pkg`): see the last lines of this file.

## 7. Base md5 and revert (every changed live file)

Each `*.new` file in `ready/engine-crates/<dim>/` has its `*.new.base.md5` (md5 of the live file it replaces, with its repo path). To revert by hand put the pre-landing content back; the md5 proves it is the same. 3D: `🦀️.rs.new`, `Cargo.toml.new`. 2D: `Cargo.toml.new`, `mirror.🦀️.rs.new`, `io-binary.🦀️.rs.new`, `retained-clone.🦀️.rs.new`, `wire-format-guard.🦀️.rs.new`. Locks: the lines in sections 3 and 5b (back up each lock before `crate-split-locks.sh`).

## 8. Landing order and counts

3D first (one mount line, two dev-dependency lines, one `[[test]]`, one lock), then 2D (two test moves, `Cargo.toml`, mirror, io file), then 5D (engine crate under option B, new members, 4 locks). Each step: `cargo check --lib` without testkit, `--tests`, `repo limits ... --strict`. Number of workspace locks that change with the shared selection-index crate: 7 (framework, 3d, 2d, 5d, bridge, fixture-sweep, hub); with the 5D relief crates: 4 (5d, bridge, fixture-sweep, hub), all already in the 7; 3D engine landing alone: 1 (3d lock, two dependency names).

## 9. Shared selection-index crate (ready, green)

`ready/engine-crates/selection-index/🔎️selection-index/` is the complete crate directory (lib `🦀️.rs`, `🔎️index` = Sorter/Sorted/Probe, `📨️messages` = Msg/Msgs/Plan and the generic message specs, `🧪️tests/🦀️.rs` + language-agnostic fixture `🔣️.json`, `📦️packages/🦀️rust/{Cargo.toml,📋️project.json}`). Tests (eng13-sel-4, exit 0, 2 passed): sort order, equal-key classes and first-equal lookup equal the fixture and a BTreeMap reference; every sort call compares at most 2 keys, every search call 1, doubling the rows at most 2.5-folds the sort turns and adds one search turn. Landing: `ready/land-all/step1-selection-index.sh check|save` copies the directory under `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/`, inserts the member line before `🔺️diff` in `🧰️framework/Cargo.toml` and the build owner before `replication-retained-span-rs` in `📋️build-owners.json` (anchor-checked, idempotent). The framework lock refreshes with `crate-split-locks.sh 🧰️framework`; the six consumer locks only change when a manifest depends on the crate (the 3D switch, section 10), so step 1 touches 1 lock and the switch touches the other 6 (7 in total). 3D keeps `UNKNOWN_SPEC` and `CASCADE_SPEC` locally (their text names Puzzle3d objects).

## 10. 3D joint landing state (m3d13-final)

Closure with a728356e305b7d3b1's m3d13-final in the enum crate (eng13-3d-pkg2, pkg wrapper `lib.rs` 4.6 KB included): wasm 223286 B / 19 files / 2676 lines; test config 274549 B / 24 files / 3371 lines. The test config is the problem (limit 262144): unit tests 34.0 KB, committed-fixtures 7.2 KB (+1.1 KB json), wire-format-guard 5.8 KB, io-binary unit 3.3 KB sit in the lib closure under cfg(test). Decision of the coordinator: all three test mounts leave the lib as `[[test]]` targets (required-features testing) and the engine switches to the shared crate. Ready files in `ready/engine-crates/3d/` (each with `.base.md5`): `🦀️.rs.new` (Tests region replaced by the Retained region, serde tag attribute widened from `test` to `any(test, feature = "testing")` because only the unit and committed-fixtures tests serialize `Puzzle3dMutation` with serde, checked with git grep over `✏️s` and `🌎️hub`), `Cargo.toml.new` (dev-deps trace and value-clone-source-testing, four `[[test]]`), `unit.🦀️.rs.new`, `committed-fixtures.🦀️.rs.new`, `wire-format-guard.🦀️.rs.new` (replace the in-place files; `super::`/`crate::` become the lib name, `extern crate semio_os_kernel as protocol`), `io-binary.🦀️.rs.new` (WireFormatGuard region removed). Expected test-config closure after the moves: the wasm closure plus testing-only items, about 220 KB, below the 245 KB goal. The runtime behaviour of the widened serde attribute can only be proved after landing (the derive guard rejects copies of the enum).

## 11. 5D seam (generic engine, option B)

`🗑️generated/eng13-seam/engine` (core, listed, spliced, `seam.rs`) is produced mechanically from any retained directory by `T/eng13-seam-xform.py <retained dir> <out>`; `variants/retained.rs` is the enum-side variant table (leaves + `impl Puzzle5dRetained for Puzzle5dMutation` + the one-line `RetainedMutation` impl and `pub type Puzzle5dMutationPreparation = engine::Puzzle5dMutationPreparation<Puzzle5dMutation>`). The trait `Puzzle5dRetained` (seam.rs) holds: spec lookup, listed leaf classification, seven projection accessors, `connect`, `removal_scope`, `shape`, `grip_id_changed`, `grip_key`, `part_key`, `inverse_skeleton`, `catalogs_row`, four `put_tail_*`, and seven splice accessors. Result: engine crate `cargo check --lib` exit 0 (eng13-seam-8) with no `Puzzle5dMutation` and no variant name anywhere in it; the engine references only snapshot, diff, document-records, kind-catalogs and the two splice payload crates, so none of them needs the enum. Monomorphisation: one real mutation type, so one instance of every generic function; no measurable wasm size change expected (generics only add the trait indirection that is statically dispatched). The enum-side check (eng13-seam-9) and a dummy second mutation type test remain open. Source note: the live `🧳️retained/🦀️.rs` is older than a26ca's `m5d12-pkgx/engine.rs` (which carries the listed `x` slots), the freeze therefore takes the core from m5d12-pkgx.

## 12. 3D landing form with m3d13-final2 (measured without a compiler)

Source: `ready/m3d13-final2.md5` (10 files, confirmed byte for byte by a728356e305b7d3b1 as the set behind m3d13-c10 exit 0 and m3d13-t22 11 of 11). `land-all-dec13.sh` now defaults `FINAL3D` to it; `record2` was run and `check 1 2 3 4 5 7` reports all bases ok. `eng13-3d-ready.py` was rerun against it (the manifest adds the shared selection-index dependency).

Closure of the 3D crate, from live per-file sizes plus the ready files (no copy of the source tree, no compiler):

| Config | Bytes | Files | Lines (upper bound) | Limit |
| --- | --- | --- | --- | --- |
| wasm lib | 211080 | 17 | about 2490 | 262144 / 32 / 4000 |
| test lib (cfg test) | 214380 | 18 | about 2550 | 262144 / 32 / 4000 |

Test targets are separate compile units: retained-mutation 26403 + 39717 json, unit 34060, committed-fixtures 7286 + 1099 json, wire-format-guard 5906. Each is far below the limits. The remaining uncertainty is the serde attribute widening, which only a compile after landing proves.

## 13. Crate-form checks of 3D final2 and step 3b

- eng13-3d-10 (`--lib`, no testkit): exit 0. eng13-3d-11 (`--tests --features testing --no-run`): exit 0 after two import fixes in the generated test copies (unit: `ColdMutation` and `ReplaceAttractionGeometry`; wire-format-guard: `Puzzle3dEngineCommand`), all previously supplied by `use super::*`. The check ran against the real enum file through the mirror, so it proves compilation of engine and moved test targets, not the 11 test results (those are a728's t22).
- The first --lib failure was the lock of the check copy only. In the real landing `save 3` and `save 3b` refresh the six workspace locks that contain the 3D crate (puzzle bridge, 2d, 5d, 3d, fixture-sweep, hub) before any check; the framework lock is refreshed by step 1.
- Step 3b (editor original emission, from `ready/mount-3d`): emission test and json (new files), editor Cargo.toml, play-snapshot root impl; after save it runs `--test editor-original-emission` and a failure does not undo step 3.

## 14. 2D landing form (m2d13-final plus test moves)

The compile unit that hosts the 2D enum and the engine is the retained-clone package (`semio-s-artifact-puzzle-2d-mutations`, mirror file `🪞️mirror/🦀️.rs`). The engine mount `mod retained; pub use retained::Puzzle2dMutationPreparation;` is already live and ungated in that mirror, so no new mount is needed; the engine files themselves replace the old ones (step 5). The old `🧮️engine` and `🟢️node` files are deleted by step 5.

Measured without a compiler (live per-file sizes from the closure reader, minus the old retained files 34798 + 6944, plus m2d13-final 178180, minus the removed mounts):

| Config | Bytes | Files | Lines (upper bound) | Limit |
| --- | --- | --- | --- | --- |
| wasm lib | about 252340 | 26 | about 3490 | 262144 / 32 / 4000 |
| test lib (cfg test) after step 6 | about 252340 | 26 | about 3500 | 262144 / 32 / 4000 |

Without step 6 the test configuration would be 289 KB. Step 6 therefore moves the `retained-clone` test (17836 B), the wire-format-guard (5620 + 120 B) and the cold unit tests (36853 B) out of the library closure into `[[test]]` targets (retained-clone, wire-format-guard, unit, all with `required-features = ["testkit"]`, paths in place), removes the `cfg(test)` mounts from the mirror, the binary io file and the enum root, and rewrites `crate::` and `use super::*` in the moved files. Margin: about 9.8 KB (3.7 percent) on bytes, about 500 lines. `turn_state()` stays behind `cfg(any(test, feature = "testkit"))`.

Step 6 files (base md5 beside each ready file): mirror, retained-clone test, wire-format-guard test, io-binary, unit test, enum root, retained-clone package Cargo.toml. Step 5 must be preceded by step 4 (the ninth far-drift part needs `RETAINED_DIAGNOSTIC_PARTS` 9).

Crate-form check copy: `🗑️generated/eng13-2d-pkg2` (built by `eng13-2d-crate.py` from a19bcb's m2d13s7 mirror package) with the engine copy `eng13-2d-eng`, which carries the 8-part far-drift variant (marked by `8-PART-VARIANT.txt`) because the live framework still has 8 parts.

## 15. 2D sorter against the shared index crate

The 2D selection scratch has its own stable bottom-up merge sort of the target index (about 14 lines, `sort`), a duplicate scan (`dups`) and an inline binary-search step in `classify` that also writes the class and row marks. The shared `Sorter` and `Probe` implement the same shape but over a permutation and a separate buffer with an extra copy-back pass per merge level, so the turn counts differ and the strict turn-growth laws and fixtures of 2D would change. It would remove about 25 lines (about 1.5 KB) and the `i/j/k/w/lo` fields, not the sorter's whole body, because `classify`'s probe is entangled with the class logic. Verdict: it does not shrink to nothing; no follow-up needed for the limits (margin above), a possible later cleanup after em12c-16 only if the turn laws are rewritten with it.

## 16. em12c-16

At 03:52 the log was still compiling (no result). Step 5 is therefore not called ready yet.

## 17. Landing script rehearsed (13 December, 05:17)

`ready/rehearse-land-all.sh <scratch directory>` runs `land-all-dec13.sh` on a copy, with a stand-in for the cargo lock refresh and no compile checks (`NOVERIFY=1`). Result: steps 1 2 3 3b 4 5 6 7 save completely, 7 to 2 undo byte for byte, a second landing is refused, an undo over a foreign edit is refused (`FORCE=1` overrides). Step 1 has no automatic undo. Not covered: the real lock refresh and all compile checks.

Mistakes found and fixed in the script:

- `check 4` compared step 3's bases, so step 4 would have been refused after 3D landed.
- Undoing step 5 lost two files whose folders were already removed, and still reported "restored".
- Undoing steps 3, 3b and 6 left the refreshed lock files in place.
- Undo overwrote edits made after the landing; a failed copy during save went unnoticed.

Run the rehearsal again whenever a ready file or the script changes.
