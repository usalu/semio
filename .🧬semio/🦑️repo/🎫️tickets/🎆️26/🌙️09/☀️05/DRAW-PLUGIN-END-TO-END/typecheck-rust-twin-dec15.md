# Rust twin of the typecheck orchestration (2026-12-15)

## Verdict: not dead, already aligned

`typecheck-latency-dec15.md` said the Rust pre-check scan (`generated::stale`) and the `produce-stale` frame were "only reached with a non-empty candidate list the host never sends". That is wrong. The TS host sends candidates whenever the compile it runs inside the `prepare` frame fails (`🏃️local/🟦️.ts`, `prepare` branch: `failing` -> program listing -> `candidates`). A clean check sends `candidates: []`.

Rust (`🏃️local/🦀️.rs`, `execute`):

1. `prepare` (TS compiles once, keeps the outcome in `prepared`).
2. `generated::stale(live, candidates)` returns at once with `[]` for an empty list (`🏭️generated-inputs/📊️observations/🦀️.rs`: `if candidates.is_empty() { return Ok(Vec::new()); }`), so a clean check sends no `produce-stale`.
3. With failing evidence and stale owners: `produce-stale` (TS clears `prepared`, asks the owners), then `compile` recompiles. Without stale owners: `compile` reuses `prepared`.
4. `missing` and `imported` evidence flows follow, as in the TS orchestrator.

So the order is compile, ask on evidence, compile, in both twins. The frame, its schema entry (`🏃️local/🔣️.json`), the Rust scan and its texts (`progress.stale`) are live code: the failing path needs them. Removing them would make the Rust host stop refreshing owners on failing evidence and diverge from TS. Nothing was removed.

## Change

Shared corpus case for the clean path: `🏭️generated-inputs/📊️observations/🧪️tests/vectors.json` gets `clean: {candidates: [], stale: []}`. Both twins assert it:

- Rust: `🏭️generated-inputs/📊️observations/🧪️tests/🦀️.rs` (`stale(&root, &[])` is empty).
- TS: `🧪️tests/🟦️.ts`, test "the neutral physical observation vectors match ..." (`typecheckStaleTargetsV1` over no contracts equals `clean.stale`).

The correction to the "Not done" paragraph of `typecheck-latency-dec15.md` is: nothing is left to remove.

## Verification

`repo capacity run -- repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-typecheck-observations` (plain `cargo` is refused by the compiler ingress; the launcher is required).
Verified: 2 observation tests pass (SEMIO_TEST_ARTIFACT_DIR set to a scratch dir). TS test not run.
