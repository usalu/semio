# Engine change set split into parts (2026-12-25)

Source: `~/.rb/work/engine/new` over `~/.rb/work/base`. Output: `~/.rb/work/parts/<part>/{origin,new}/<repo path>`; `origin` is the file as after the earlier parts.
Paths below: `P/` = the remodeling artifact folder, `E/` = its `⚙️engine/`, `ED/` = its `✏️editor/`. `(new)` = file that does not exist in base.

## Contents and dependencies

- **1 camera placement** (needs nothing): sfm, features, sparse stages, capture crate with priors and diagnosis, the engine side of priors and diagnosis counts (the sparse stages call them), measured depth and frame masks, focal ratio 0.8, shuffled-ring pair-graph test, `📋️build-owners.json` row.
- **2 nearest-camera dense sources** (no dependency on 1 in code; its files carry part 1's text): `source_camera_indices` with view axes, the axes hunk, dense-views tests.
- **3 region rule** (needs 1: `metric`, capture-priors): `ViewReach`/`supported`, `view_reaches`/`view_cones`, `meshing_region`, `clip_depth_map`, **and the explicit document region** (`RegionBox`, `EngineParams.region`), because both go through `clip_depth_map` and `meshing_region`.
- **4 lattice** (needs 1: `metric`; independent of 3 in code): `lattice_voxel`, `pixel_footprint`, `lattice_facts`, report fields, lattice tests and fixture.
- **5 session and inspection** (needs 1 and 3, the latter for `RegionBox`): engine `🔎️inspection`, the whole reconstruction session, its Cargo.lock `io` line, the diagnosis TS oracle (it reads the session's run vocabulary).

Parts were cut in order. To skip one, three-way merge (`origin`, `new`) as the landing script does instead of copying files.

## Files per part

### 1-camera-placement

- `P/Cargo.lock`
- `P/Cargo.toml`
- `E/🌟️feature/🔎️detectors/🦀️.rs`
- `E/🌟️feature/🧪️tests/🔬️unit/🦀️.rs`
- `E/🌟️feature/🧬️descriptors-matching-and-flow/🦀️.rs`
- `E/🏭️reconstruction/🎛️engine-vocabulary/🦀️.rs`
- `E/🏭️reconstruction/🏗️engine-core/🦀️.rs`
- `E/🏭️reconstruction/👁️preview-and-products/🦀️.rs`
- `E/🏭️reconstruction/📦️packages/🦀️rust/Cargo.toml`
- `E/🏭️reconstruction/🔬️sparse-stages/🦀️.rs`
- `E/🏭️reconstruction/🦀️.rs`
- `E/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️pair-selection/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️unit/🌆️realistic-capture/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️unit/🦀️.rs`
- `E/📸️sfm/📐️geometry/🔀️two-view/🦀️.rs`
- `E/📸️sfm/🦀️.rs`
- `E/📸️sfm/🧪️tests/🔬️unit/🎯️five-point-and-diagnostics/🦀️.rs`
- `E/📸️sfm/🧪️tests/🔬️unit/🦀️.rs`
- `E/📸️sfm/🧪️tests/🔬️unit/🧭️incremental-tests/🦀️.rs`
- `E/📸️sfm/🧭️seed-and-registration/🦀️.rs`
- `E/📸️sfm/🧱️incremental-state/🦀️.rs`
- `E/🌟️feature/🧪️tests/🌒️dim-half/🟦️.ts` (new)
- `E/🌟️feature/🧪️tests/🧫️fixtures/🌒️dim-half.json` (new)
- `E/🌟️feature/🧪️tests/🧫️fixtures/🧱️repeated-pattern.json` (new)
- `E/🌟️feature/🧪️tests/🧱️repeated-pattern/🟦️.ts` (new)
- `E/🏭️reconstruction/🧪️tests/🔀️shuffled-ring/🟦️.ts` (new)
- `E/🏭️reconstruction/🧪️tests/🔬️unit/🔎️marker-cube/🦀️.rs` (new)
- `E/🏭️reconstruction/🧪️tests/🔬️unit/🧷️capture-priors-run/🦀️.rs` (new)
- `E/🏭️reconstruction/🧪️tests/🧫️fixtures/🔀️shuffled-ring.json` (new)
- `E/🏭️reconstruction/🧪️tests/🧷️capture-priors/🟦️.ts` (new)
- `E/🏭️reconstruction/🧷️capture-priors/🦀️.rs` (new)
- `E/🏭️reconstruction/🩺️capture-diagnosis/🦀️.rs` (new)
- `E/📸️sfm/🥇️seed-ranking/🦀️.rs` (new)
- `E/📸️sfm/🧩️partial-models/🦀️.rs` (new)
- `E/📸️sfm/🧪️tests/🔬️unit/🪜️camera-solver-tests/🦀️.rs` (new)
- `E/📸️sfm/🧪️tests/🧫️fixtures/🪜️camera-solver.json` (new)
- `E/📸️sfm/🧪️tests/🪜️camera-solver/🟦️.ts` (new)
- `E/📸️sfm/🧷️known-cameras/🦀️.rs` (new)
- `E/📸️sfm/🪜️camera-solver/🦀️.rs` (new)
- `E/🩺️capture/📦️packages/🦀️rust/Cargo.toml` (new)
- `E/🩺️capture/📦️packages/🦀️rust/🦀️.rs` (new)
- `E/🩺️capture/🔣️.json` (new)
- `E/🩺️capture/🦀️.rs` (new)
- `E/🩺️capture/🧪️tests/🦀️.rs` (new)
- `E/🩺️capture/🧪️tests/🧫️fixtures/🧷️capture-priors.json` (new)
- `E/🩺️capture/🧪️tests/🧫️fixtures/🩺️capture-diagnosis.json` (new)
- `E/🩺️capture/🧪️tests/🧷️priors/🦀️.rs` (new)
- `E/🩺️capture/🧪️tests/🩺️diagnosis/🦀️.rs` (new)
- `E/🩺️capture/🧷️priors/🦀️.rs` (new)
- `📋️build-owners.json` (origin = live file; base has none)

### 2-nearest-camera-sources

- `E/🏭️reconstruction/🎛️engine-vocabulary/🦀️.rs`
- `E/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️dense-views/🦀️.rs`

### 3-region-rule

- `E/🏭️reconstruction/🎛️engine-vocabulary/🦀️.rs`
- `E/🏭️reconstruction/🦀️.rs`
- `E/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️view-support/🦀️.rs` (new)
- `E/🏭️reconstruction/🧪️tests/🔭️view-support/🟦️.ts` (new)
- `E/🏭️reconstruction/🧪️tests/🧫️fixtures/🔭️view-support.json` (new)
- `E/🏭️reconstruction/🧷️capture-priors/🦀️.rs`

### 4-lattice

- `E/🏭️reconstruction/🎛️engine-vocabulary/🦀️.rs`
- `E/🏭️reconstruction/🏗️engine-core/🦀️.rs`
- `E/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️scale/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🔬️unit/🌆️realistic-capture/🦀️.rs`
- `E/🏭️reconstruction/🧪️tests/🧫️fixtures/🐘️large-capture.json`
- `E/🏭️reconstruction/🧪️tests/🧊️lattice/🟦️.ts` (new)

### 5-session-and-inspection

- `P/Cargo.lock`
- `E/🏭️reconstruction/🦀️.rs`
- `ED/🧵️reconstruction-session/🎁️products-and-outbox/🦀️.rs`
- `ED/🧵️reconstruction-session/🏃️run-job/🦀️.rs`
- `ED/🧵️reconstruction-session/📦️packages/🦀️rust/Cargo.toml`
- `ED/🧵️reconstruction-session/🔑️trace-checkpoint-and-ingestion/🦀️.rs`
- `ED/🧵️reconstruction-session/🔣️.json`
- `ED/🧵️reconstruction-session/🦀️.rs`
- `ED/🧵️reconstruction-session/🧪️tests/🔬️unit/🦀️.rs`
- `ED/🧵️reconstruction-session/🧪️tests/🧫️fixtures/🔣️.json`
- `ED/🧵️reconstruction-session/🧭️run-contract/🦀️.rs`
- `E/🏭️reconstruction/🔎️inspection/🦀️.rs` (new)
- `E/🏭️reconstruction/🧪️tests/🩺️capture-diagnosis/🟦️.ts` (new)
- `ED/🧵️reconstruction-session/🔎️inspection/🦀️.rs` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🔎️inspection-store/🟦️.ts` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🔎️inspection-store/🧫️fixtures/🔣️.json` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🔎️inspection-store/🧬️schema/🔣️.json` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🟦️.ts` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🧫️fixtures/🔣️.json` (new)
- `ED/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🧬️schema/🔣️.json` (new)
- `ED/🧵️reconstruction-session/🧷️frame-priors/🦀️.rs` (new)

## Defects already in `engine/new` (kept, so that the parts reproduce it exactly)

Two TypeScript oracles import paths that do not exist, because fixtures and schema moved to `E/🩺️capture/`:

- `🧷️capture-priors/🟦️.ts` (part 1): the fixture.
- `🩺️capture-diagnosis/🟦️.ts` (part 5): the schema and the fixture.

Corrected files are in `~/.rb/work/parts/fix-ts-paths-1` and `fix-ts-paths-5`; apply each after its part. Not run.

## Checked (static scripts only)

- Parts 1..5 applied in order onto base give `engine/new` byte for byte (build-owners excluded); every `origin` matches the preceding state.
- After part 1, a name scan finds no reference to a symbol that only later parts define (the only hits are `contains` and a local `paired`, which are unrelated), and no long name removed by the set is still referenced. This is a name scan, not name resolution.
- `include_str!`, `#[path]` and TS imports resolve, except the two above.

## Unverified

- Nothing is compiled, type-checked or run: no part is known to build or pass tests, and no accuracy law was measured per part. Which part carries the red laws is unknown.
- Behaviour after part 1 alone differs from both base and the full set (base region, lattice and dense sources with the new cameras). Run-outcome numbers in the session fixtures are only updated in part 5, so base session tests may fail after parts 1 to 4.
- Hand-made intermediate text, present in no earlier tree: `capture-priors` without `clip_depth_map` (parts 1 and 2); the measured-depth block without its clip call; `engine-core` without `lattice_facts` (parts 1 to 3); the vocabulary with the view rule but no lattice (part 3).
- `🌎️hub/Cargo.lock` also locks the reconstruction crate; no capture entry was added there (the landing script adds none either).
- The landing script reads `engine/new`; to land one part, point its `new` and `origin` at the part folder. With part 1 it would also create `base/📋️build-owners.json`; drop that file from the part first if unwanted. Its crate registration and preflight were not run.
- Live differs from base in these changed files, so they need the merge: `P/Cargo.lock`, `P/Cargo.toml`, `E/🏭️reconstruction/📦️packages/🦀️rust/Cargo.toml`.
- `~/.rb/work/engine/held` (a different set of files, among them pair verification and focal estimation that `engine/new` does not have) was not touched or included.

## Round 4: `~/.rb/work/engine/no-region` (the set to build and land; supersedes parts 3 and 4 above)

`new` + `origin` (73 files, 34 with an origin) = base + parts 1, 2, 4 (changed, below) + part 5 without the document region + the TS path corrections. `meshing_region` is as landed; no `ViewReach`, `clip_depth_map` or engine `RegionBox`. `📋️build-owners.json` is not in it (the landing script registers the crate).

- **Lattice:** `lattice_voxel(requested, truncation, footprint, extent)` is today's rule as a pure function; the footprint-factor rule, its constants, fixtures and oracle are gone. `lattice_facts` and the report fields stay. Laws: base's cells law (128, 40, 24) unchanged, plus one pinning default and explicit settings (with its mathjs oracle).
- **Document region:** the model still holds `region`, but the engine ignores it as in base: `region_box`, `run_engine_params`, the region line of the input digest and their tests, fixture and schema entries are removed. 3b restores them.
- **Build:** `T/🗑️generated/engine-round-4-build.sh [stage]`, under a held turn; it runs `🐍️cargo-multi-test.sh` under `🐍️granted.sh` (`SEMIO_BUILD_MB`, default 1500; jobs default 2) with `SEMIO_TRACK=engine/no-region`, which `🐍️frozen-framework.sh` resolves to the tree without any script change. Stage `engine-round-4`, log `engine-round-4.log` beside it.
- **Landing:** `🐍️land-engine-cameras.py` hardcodes `engine/new` and `engine/origin`; point both at `engine/no-region/…`.

### To re-record or re-measure after the build

`ED/🧵️reconstruction-session/🧪️tests/🧫️fixtures/🔣️.json` still carries the numbers of `engine/new`, which were not recorded with this combination:

- `cases[1]`: `verdicts` 52769, `lastStep.args[0]` 62, `appendContentOps` 42, `counters.densePoints` 34917.
- `cases[2]`: `verdicts` 269450, `lastStep.args[0]` 189, `appendContentOps` 137, `counters.densePoints` 34283.
- `cases[0].lastStep.reason` `captureFewPhotos` follows from the code, not from a recording.

Also to measure, not to edit blindly: the two accuracy laws and the realistic-capture bounds (completeness, p90), lattice cells and triangle counts of the synthetic orbit, and any other count-pinned engine law the new cameras move.

## Part 3b: `~/.rb/work/parts/3b-region-reach` (for later, on top of `no-region`)

Region box, view rule, `clip_depth_map` and the session's document region again, with a changed reach: each camera reaches at least 1.2 median depths and at least 1.05 times the farthest point it observes that 3 cameras see and that lies in the region-of-interest set (`region_points`: convergence sphere, else all). `view_reaches` now takes cameras, points and observations.

New law: raised orbit (24 cameras, radius 2.6, height 2.2) around a cube of half side 1 with a far table; each side's lowest quarter at least 95 % supported, table dropped. In the mathjs oracle the old rule gives 70 % per side, the new one 100 % (margins 1.0 to 1.1 all pass), and the five existing captures still pass. The sparse points are synthetic (dense top, few low points, no occlusion beyond back faces); this does not show that the measured completeness of 0.878 is fixed.

Files:
- `✏️editor/⚙️engine/🏭️reconstruction/🎛️engine-vocabulary/🦀️.rs`
- `✏️editor/⚙️engine/🏭️reconstruction/🦀️.rs`
- `✏️editor/⚙️engine/🏭️reconstruction/🧊️dense-and-meshing-stages/🦀️.rs`
- `✏️editor/⚙️engine/🏭️reconstruction/🧪️tests/🔬️view-support/🦀️.rs`
- `✏️editor/⚙️engine/🏭️reconstruction/🧪️tests/🔭️view-support/🟦️.ts`
- `✏️editor/⚙️engine/🏭️reconstruction/🧪️tests/🧫️fixtures/🔭️view-support.json`
- `✏️editor/⚙️engine/🏭️reconstruction/🧷️capture-priors/🦀️.rs`
- `✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs`
- `✏️editor/🧵️reconstruction-session/🔑️trace-checkpoint-and-ingestion/🦀️.rs`
- `✏️editor/🧵️reconstruction-session/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🟦️.ts`
- `✏️editor/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🧫️fixtures/🔣️.json`
- `✏️editor/🧵️reconstruction-session/🧪️tests/🧷️frame-priors/🧬️schema/🔣️.json`
- `✏️editor/🧵️reconstruction-session/🧷️frame-priors/🦀️.rs`

## What was run for round 4

- `bun test` on a scratch copy: the 9 new TypeScript oracles of `no-region` (21 tests) pass; the 3b view-support oracle passes.
- Static checks: `no-region` origins equal base, JSON parses, `include_str!` and TS imports resolve, brackets balance, `meshing_region` equals base, no reference to the removed engine names.
- **Not run:** any Rust compile or test, the build script (`sh -n` only), the memory grant, the landing script.
