# Energy browser release: state and blockers (2026-11-28)

Status: NOT confirmed. The Energy queue was killed on purpose: it only repeated the same `initialization` failure.

## 1. Admission broker: not the cause
- `admitWaitersV1` / `schedule()` admit an over-budget unit only while nothing else of the broker runs (the stall bound forces exactly one). New test `admission/🧪️tests/⌛️deadlines` ("two units that each exceed the budget run one after the other") pins this and passes.
- The unit-cache "taking the compile slot" line after 60 s only moves the unit into the broker queue.
- The earlier "both ran at once" reading came from cargo printing all failures together at the end. The previous log shows `initialization` reporting "nothing running" while `mutations` was still queued.
- One observation to check: at 00:52:32 `mutations` (2.4 GB) and `initialization` (0.8 GB) were sampled together. Not reproduced by the broker test; worth a look in the next run (the units may have been different phases of one build, or the sample caught a finishing process).

## 2. Per-unit peak
- `-Z threads=0` is capped by the Rust scheduler to the admitted parallelism, which for a lone unit is large. Change: `SERIAL_CRATES` in `admission/🦀️.rs` now also compiles `energy_model_snapshot`, `_mutations`, `_initialization` with one front-end thread and no parallel back end. Corpus cases and the Python oracle were extended (4 new cases); `🧵️frontend-threads` 4/4 and `⌛️deadlines` 7/7 pass.
- Measured (15 s samples of resident memory, plus the broker's own `peaked at`):
  - `snapshot`: 3568-4437 MB before, 2821 MB sampled and 4464 MB broker-reported with serial. No carving entry exists (library budget 1536 MB).
  - `mutations`: 8.23 GiB before (SIGTERM), 4449 MB sampled with serial.
  - `initialization`: SIGTERMed at 10.27 and 10.48 GiB (coordinator, with the serial compile as well): the single-thread front end is not enough for it.
- Carving budgets were set by the coordinator (mutations 8428/9270, initialization 10271/11298). I did not lower them: no run completed.
- `releaseMemoryPackages` (opt-level 1) showed no benefit; revert it after Energy is confirmed (not done, to avoid restarting the build).

## 3. `g1-m05` (64 GB Windows worker) does not claim beyond-host units
- Its readiness is stuck in the `workspace` stage (5/5, 5 attempts, 1 timeout in 12 h, load about 14.6 on 16 cores); it never reaches `ready` and has `offloadedIn` 0.
- The offload policy talks about "other machines of the same platform and toolchain"; `g1-m05` is `windows-amd64`, the requesters are macOS. Even when ready it would likely not be matched (read from comments, placement code not traced).
- Not fixable from here without access to that machine or a cross-platform offload redesign.

## 4. Can Energy follow BIM (no `retained`)? No, not without a regression
- Why `retained`: `EnergyModelMutation` must implement `RetainedMutation<EnergyModelSnapshot>` because the editor and the initialization crate use `PagedOneItemPreparationFactory<_, _, MutationApplyEdit<_, _>>` (its bound `M: RetainedMutation<S>`), `DocumentStoreOwners` retained custody, and `OriginalArtifactEditorBirth` / `EnergyModelGenesis` (`OriginalStoreGenesisOwner`). The derive's `retained` flag generates that dispatch per variant (about 17 methods plus a state enum each).
- BIM does not use that contract: its editor returns `store::cold_mutation_apply_preparation_factory::<S, M>()` and has no genesis owner or `OriginalArtifactEditorBirth`. Only process3d, Energy and raster have adopted the original-birth contract so far.
- Following BIM would mean removing Energy from that contract: cold preparation factory in the editor, deleting `EnergyModelGenesis` and the config genesis, `OriginalSingleWindowRegistration`, and the 29 retained leaf/test files, with 623 files naming `EnergyModelMutation`. That drops the bounded retained-custody behaviour deliberately adopted, so it is a design decision, not a clean refactor. I made no source change for it and ran no prototype build.
- Remaining option: framework split (nested family aggregates for `#[derive(Mutations)]` with `retained`), see `🔬️energy-model-carve-1127.md`.

## Changed files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs` (SERIAL_CRATES)
- `.../🎟️admission/🧪️tests/🧵️frontend-threads/🔣️.json`, `🐍️.py`
- `.../🎟️admission/🧪️tests/⌛️deadlines/🟦️.ts`
- ticket helper `energy-rss-watch.sh`

## 5. Localized carve of `semio-s-artifact-energy-model-initialization` (2026-11-28): stopped, nothing split
Step 1, self-profile: not possible through the repo tools.
- `repo cargo -- rustc -p semio-s-artifact-energy-model-initialization --lib --profile check -- -Z time-passes` is refused by the ingress: "Cargo compiler forwarding belongs to original repository admission". No `-Z` flag, `RUSTFLAGS` or `cargo llvm-lines` can be passed, so there are no time-passes or self-profile numbers. (Reproducing the exact rustc command line by hand would bypass the admission gate, so I did not.)
- Evidence that exists: release wasm32-wasip2 rlibs from the serial runs are `mutations` 549-558 MB and `snapshot` 270-276 MB, both complete; `initialization` has never produced one (1.26 GB per the earlier redeploy log, from 3.7 KB of source). With the serial compile `mutations` finishes at about 4.4 GB sampled, so only `initialization` is still over the host.

Step 2, why a split of this crate is unlikely to help (structure, not measured):
- The crate names exactly one concrete pair, `(EnergyModelSnapshot, EnergyModelMutation)`, and one factory type, `PagedOneItemPreparationFactory<_, _, MutationApplyEdit<_, _>>`. Everything heavy hangs off that factory: `DocumentStoreOwners::shared_semantic_source_demands` / `admit_source_constructor_with_shared_semantic_preparation` instantiate the native semantic preparation, which needs `RetainedMutationOwner<S, M>` (the 390-variant state enum of the derive) with its drop, retirement and demand glue. `EnergyModelGenesis` only names the catalog type; it adds no separate generic instantiation, and the config genesis lives in the editor-config crate, not here.
- A split would therefore produce one crate holding the factory and owners (still carrying all of that glue) and a trivial genesis crate, so the heavy piece stays at roughly today's peak. The state-enum glue is defined by the derive in the mutations crate; only a framework change (non-generic `#[inline(never)]` entry points emitted by the derive in the mutations crate, or nested family aggregates) moves it out of every consumer. The editor crate instantiates the same factory again, so it will need the same treatment.
- No piece can be shown to fit under about 7 GB, so I stopped before editing, as instructed. No source, manifest or carving change was made in this step.

Next step options: (a) framework change in the `Mutations`/`retained` derive so that the retained owner operations are concrete and compiled once in the mutations crate; (b) allow `-Z time-passes`/self-profile for one named crate through the ingress (a policy change for the coordinator) and repeat step 1.
