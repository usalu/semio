ready to land: /Users/ueli/semio-wave-sp/1203/N9b/stage (queued as N9b after N9)

# N9b: unused dev-dependency edges out of the semio artifact workspace + workspace-wide detector

## 1. What the stage changes (17 Cargo.toml rows + 17 lock lines, one workspace)
Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio`. Removed one `[dev-dependencies]` row and the matching `dependencies` line of the crate's `[[package]]` entry in that workspace's `Cargo.lock` (18 files: 17 Cargo.toml + Cargo.lock).
- The six crates asked for (all `semio-s-artifact-stdio-semio`): flow-examples, flow-schema, flow-snapshot, flow-mutations, flow-set-node-position, flow-mut-family.
- Eleven more crates of the same two edges the detector ranked above everything else in this workspace: drawing, drawing-io, drawing-binary, drawing-schema, drawing-snapshot, drawing-inferences, drawing-editor, drawing-mut-family, drawing-mut-family-2 (all `semio-s-artifact-stdio-semio`) and base-examples, base-examples-2 (`semio-s-artifact-stdio-semio-snapshot`).
- Not touched: flow-io (N9 owns it; the lock merge of N9 and N9b is clean: `git merge-file` of both stage locks has 0 conflicts and 18 removed lines), the facade `semio-s-artifact-stdio-semio-flow` (its `[[test]]` uses the crate), the workspace declarations (many users).

## 2. Proof that the edges are unused
For each crate: no token `semio_s_artifact_stdio_semio` / `..._semio_snapshot` and no hyphenated name in any source of the crate (crate dir minus nested crates, `[lib]`/`[[test]]`/`[[bench]]`/`[[example]]`/`build` paths, `#[path]` and `include*!` targets, `mod x;` files, `include!(concat!(..))` literals; tests, benches, examples, build.rs included). Same check over every `.rs` of the whole flow subset by `grep`: the six crate dirs hold only `Cargo.toml` + `🦀️.rs`. No macro can expand to the crate: none of the proc-macro crates or `macro_rules!` files in each crate's closure names it (`macro_risk` empty for all 17); `🧰️framework` mentions the identifier only in two JSON fixtures.
Resolver proof: `cargo +nightly metadata/test --unit-graph --offline --locked` (wrapper and rustc overridden, nothing compiled, target dir in my stage) passes on the overlay with the edited lock; `--locked` refuses a wrong lock.

## 3. Measured: lib-test unit graph, same overlay, before = pristine clone, after = edited
Command per crate: `cargo test -p <crate> --lib --no-run --unit-graph --offline --locked`.
| crate | units before -> after | packages before -> after | packages removed | new packages | unit feature sets lost/changed |
|---|---|---|---|---|---|
| flow-snapshot | 913 -> 753 (-160) | 731 -> 572 | 159 | 0 | 0 |
| flow-schema | 913 -> 754 (-159) | 731 -> 573 | 158 | 0 | 0 |
| flow-examples | 913 -> 755 (-158) | 731 -> 574 | 157 | 0 | 0 |
| flow-set-node-position | 913 -> 756 (-157) | 731 -> 575 | 156 | 0 | 0 |
| flow-mut-family | 913 -> 756 (-157) | 731 -> 575 | 156 | 0 | 0 |
| flow-mutations | 913 -> 758 (-155) | 731 -> 577 | 154 | 0 | 0 |
| drawing-snapshot | 974 -> 805 (-169) | 785 -> 617 | 168 | 0 | 0 |
| drawing-inferences | 974 -> 806 (-168) | 785 -> 618 | 167 | 0 | 0 |
| drawing-schema | 974 -> 806 (-168) | 785 -> 618 | 167 | 0 | 0 |
| drawing-mut-family | 974 -> 808 (-166) | 785 -> 620 | 165 | 0 | 0 |
| drawing-mut-family-2 | 974 -> 808 (-166) | 785 -> 620 | 165 | 0 | 0 |
| drawing-editor | 974 -> 810 (-164) | 785 -> 622 | 163 | 0 | 0 |
| drawing-binary | 974 -> 811 (-163) | 785 -> 623 | 162 | 0 | 0 |
| drawing-io | 974 -> 812 (-162) | 785 -> 624 | 161 | 0 | 0 |
| drawing | 974 -> 813 (-161) | 785 -> 625 | 160 | 0 | 0 |
| base-examples-2 | 874 -> 713 (-161) | 692 -> 532 | 160 | 0 | 0 |
| base-examples | 874 -> 714 (-160) | 692 -> 533 | 159 | 0 | 0 |
Every removal is a pure subtraction: nothing added, and no remaining unit changed its feature set (checked per package/target in `cmp.py`), so no test relies on feature unification through the removed edge. The tree moved since N9 (913/974 units), numbers are for the live tree at 15:25-15:40. Per-crate removed-package counts equal the detector's model (kind-aware graph from the tomls + lock) for the flow crates, so the model is validated against Cargo's planner.
Not run: an actual compile or test run (load 70-110, no build budget). A compile must be confirmed by the train's gate.

## 4. Workspace-wide detector (kept: `/Users/ueli/semio-wave-sp/1203/N9b/detect.ts`, run `SHARD=i/n bun detect.ts <repo> <out.json>`)
Read-only. For every Cargo workspace with a tracked lock (186, tickets excluded): every dev-dependency row that the declaring crate's sources never name (rules above, hyphen names too) and that is not also a normal/build dependency (feature-only rows excluded). Delta = packages reachable from the crate (all kinds at the root, normal+build below, registry packages from the lock) that disappear without the row. Result: 4612 unused rows in 130 workspaces (1601 with no proc-macro/macro_rules hit; 96 with delta >= 50, 246 with delta >= 10); full list `/Users/ueli/semio-wave-sp/1203/N9b/unused-all.json`.
Top 20 by reachable-package delta:
| # | delta | crate | unused dev-dependency | workspace | status |
|---|---|---|---|---|---|
| 1 | 704 | semio-s-artifact-stdio-docx | semio-s-artifact-animate-presentation-examples | stdio/docx | not fixed: > few hundred; lock cannot resolve offline (`lzma-rust2` not in cache) |
| 2 | 487 | semio-s-artifact-raster-raster-mutations-pixels-tests | semio-s-artifact-raster-raster-io (features testkit) | raster | not fixed: see below |
| 3 | 362 | semio-s-artifact-layout-layout-editor | semio-s-artifact-forms-forms | layout | not fixed: an orphan test file references it |
| 4 | 173 | semio-s-artifact-layout-layout-mutations-frames | semio-s-artifact-layout-layout-engine | layout | not fixed: see below |
| 5-22 | 153-168 | the 17 semio crates of section 1, plus flow-io (153, N9) | stdio-semio / stdio-semio-snapshot | semio | fixed here (flow-io: N9) |
Next after those: semio-framework-value-snapshot-read -> semio-os-io (137), nine `semio-framework-3d*` crates -> semio-os-store-test-support (118-119 each), draw-drawing-io/editor/write -> semio-s-artifact-stdio-pdf (92-99), semio-os-flow-extensions-laws -> semio-plugin (97).
Most frequent unused rows overall (low delta, they are in the closure anyway): semio-framework-async-macros 600, test-original-snapshot-owners 520, serde 400, semio-framework-trace 270, serde_json 218.

Why items 1-4 are not staged:
- Cargo cannot resolve docx, layout and raster offline at all, pristine either (missing from the local registry cache: `lzma-rust2`, `unicode-normalization 0.1.26`, `js-sys 0.3.107`). Without Cargo I can neither verify the lock (docx would also orphan ~700 lock packages) nor run the feature-set comparison that justified the 17 staged edits. A hand edit would be unverified.
- raster: the row carries `features = ["testkit"]`; unused by name but possibly a feature-unification dependency for the sibling crates mounted by the companion `🦀️.rs`; needs a Cargo run.
- layout-editor: `✏️editor/🧪️tests/🔬️unit/🎞️intrinsic/🦀️.rs` uses `semio_s_artifact_forms_forms` but no crate mounts that file (orphan test). Decide: wire it (keep the edge) or delete the orphan.
- docx (704) exceeds the few-hundred blast-radius cap I was given.
These four are the best next candidates once someone with network or a warm registry can run `cargo metadata --locked` for them; the detector command above regenerates the list.

## 5. Notes
- Detector pitfalls fixed while building it (any reimplementation must keep them): `[lib] path` can sit outside the crate dir (docx/layout/raster tests crates load `../../🦀️.rs`), so `mod x;`, `#[path]` and `include!` must be followed from the lib file; nested crate dirs must be pruned; Cargo.toml key vs `package =` rename.
- EPW lock untouched (still stale against the live framework, see N9).
- Scratch: `/Users/ueli/semio-wave-sp/1203/N9b/ov` (clones, symlinks deleted, `find -type l` empty; every write guarded by a realpath check in `rmdev.py`/`add.py`); nothing was written to live. Delete `ov` after landing.
- Stage: `/Users/ueli/semio-wave-sp/1203/N9b/stage` (stage.json bases = live hashes, all verified unmoved at 16:2x).
