# Graph Inference Closure (native producer)

Status: implemented and unit-verified; the TS oracle diff, `repo inputs` diff and the reader round trip could NOT be run, because of other agents' concurrent breakage (below).

## What was done (per item)

1. Import closure: not ported. TS production runs in late mode, so closures are symbolic `closureRef` markers whose recipe is `sha256(canonical sorted JSON)`. The producer reproduces the recipes (`native-target`, `generic-target`, `native-command` fallback) and the interning order, which is all that target equality needs. A faithful TS module-graph walker (router kept-words, tsc resolution) stays unported by design.
2. Cargo lock and nextest: `native::lock(manifest)` yields `SEMIO_CARGO_LOCK_<sha256 {"version":1,"manifest":M}>` and the lock text. The producer publishes it to `build-lock-closures/<key>.json`; 5070 files were written on the real seal. The nextest input is `<workspace scope>/.config/nextest.toml`. The `cargo-lock-owner` tool group is interned.
3. `nativeInterface` for `check` and the `dependsOn` of generator contracts: ported (`dependency_input`, `preparation`, `generator_targets`). The taxonomy is read from the workspace at run time. A missing taxonomy file means no contracts.
4. Compact `{input, projects}`: the producer emits `projects: {closureOf: <owner>, tests: <bool>}`. The assembly end row carries `nativeClosures: {owner: {direct, tests}}`. The one expansion point is the generation reader (`🧩️assembly/🦀️.rs` `expand_closures`), which turns it back into the full sorted project list before any TS or Rust consumer sees it. The `TAIL` schema and the `End` struct accept `nativeClosures`.
5. `value-resident-rs`: the sealed generation 11 has 5401 owners, 0 `catalogueUnavailable`, and both `@semio-tech/value-resident` and `@semio-tech/value-resident-rs`.
6. Cache: native-owner-wrapped targets and generic cached command targets keep `cache: true` when a stage is present. The old clamp applies only without a stage (unit vectors). Generic targets are therefore keyed more broadly than TS, because input precision is not ported. That is over-keying, so it is safe.
7. `repo inputs --graph-policy=current`: a declined native read now exits 1 (`🗂️queries/🦀️.rs`), so it no longer falls through to the TS `graph.host.plan` and starts a run. The TS planner hang itself is avoided, not fixed.

## Verification

- `cargo test -p semio-framework-repo-graph-producer`: 20 lib, 2 inference-vector and 7 target tests, all passing.
- Fixture changes (the new behaviour is TS-faithful: a native dependency without a manifest refuses the project): `cases.json` gives `libs/b` a `Cargo.toml` (`name = "proj"`) and lists it in the expected roster files.
- Real seal with a release build, `repo graph --graph-policy=fresh`: generation 11, 5401 projects, 18792 targets, 97933 edges. Cold wall time was 64 s to 90 s under host load 10 to 30 (target under 20 s was not reached; the machine was saturated). Warm timing was not measured cleanly.
- The first seal attempts failed with `graph custody store refused the publication: Unavailable` while the host disk was almost full. They succeeded after the coordinator freed space.
- Reader unit test `closure_tests` (expansion) was added in `🧩️assembly/🦀️.rs`. It passes (1 passed in `semio-framework-repo-library-build-graph --lib`).

## Not verified (blockers outside this change)

- The TS oracle dump (`graph-inputs-ts-run.sh`) fails: missing modules, then `admitRepositoryCargoLaunchV1` refuses. The 21-project diff and the 20-target `repo inputs` diff were NOT run.
- `repo show project` on the new binary panics: `generation document schema: unsupported JSON Schema keyword sha256`. Cause: another agent's new `🕰️generations/🧬️schema/🗜️runtime/🔣️.json` (root `sha256`) read as a schema by `📖️documents/🦀️.rs`. Not touched here.

## Known deviations from TS

- Project-level `SEMIO_SOURCE_CLOSURE_*` / `nativeSources` named inputs are not produced.
- Input-precision rules and vitest owner-command wrapping are not ported.
- `runsTests` uses a heuristic: the command tokens contain test, owner-command or verify, or the target name starts with `test`.
- The `generatedDependencies` fact (dependsOn from the real closure) is approximated by generator contracts only.
- Unwrapped native targets are recognised by the cargo driver text and the heads regex.

## Changed files (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`)

- `🕸️graph/🏭️native-producer/`: `native.rs` (new), `targets.rs`, `assembly.rs`, `🦀️.rs`, `policy.rs`, `🧬️schema/🔣️.json`, `🧪️tests/targets.rs`, `🧪️tests/inference-vectors.rs`, `🧪️tests/🦀️.rs` (debug print added then removed), `🧪️tests/cases.json`.
- `🕸️graph/🔍️projection/🧩️assembly/🦀️.rs` (expansion, `nativeClosures`, test).
- `🗂️queries/🦀️.rs` (declined read exits 1).
- This report: the ticket folder `graph-inference-closure.md`.
